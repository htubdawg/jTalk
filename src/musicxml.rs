use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use roxmltree::{Document, Node};

use crate::english::{Pronunciations, Sound, distribute, is_nucleus, lyric_syllables, weight};
use crate::performance::{DynamicPoint, SungNote};
use crate::timing::preferred_duration;
use crate::{Cue, Performance, Phone, Pitch, Plan, Result, invalid, midi_hz};

const MAX_XML_BYTES: u64 = 16 * 1024 * 1024;
const EPSILON: f64 = 1e-8;

#[derive(Clone, Debug, Default)]
pub struct SongOptions {
    /// MusicXML part ID, or the exact displayed part name.
    pub part: Option<String>,
    pub verse: Option<String>,
    pub voice: Option<String>,
    pub staff: Option<String>,
    /// Quarter notes per minute when the score has no initial tempo.
    pub default_bpm: Option<f64>,
}

type Element<'a, 'input> = Node<'a, 'input>;

fn named(node: Element<'_, '_>, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name
}

fn child<'a, 'i>(node: Element<'a, 'i>, name: &str) -> Option<Element<'a, 'i>> {
    node.children().find(|&node| named(node, name))
}

fn text<'a>(node: Element<'a, '_>, name: &str) -> Option<&'a str> {
    child(node, name)
        .and_then(|node| node.text())
        .map(str::trim)
}

fn number(value: &str, label: &str) -> Result<f64> {
    let parsed: f64 = value
        .parse()
        .map_err(|_| invalid(format!("invalid MusicXML {label}: {value}")))?;
    if !parsed.is_finite() {
        return Err(invalid(format!("invalid MusicXML {label}: {value}")));
    }
    Ok(parsed)
}

fn read_xml(reader: impl Read, maximum: u64) -> Result<String> {
    let mut bytes = Vec::new();
    reader.take(maximum + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > maximum {
        return Err(invalid("MusicXML document exceeds the size limit"));
    }
    Ok(String::from_utf8(bytes)?)
}

fn score_xml(path: &Path) -> Result<String> {
    let file = File::open(path)?;
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mxl"))
    {
        let mut archive = zip::ZipArchive::new(file)?;
        let manifest = read_xml(archive.by_name("META-INF/container.xml")?, 65_536)?;
        let document = Document::parse(&manifest)?;
        let rootfile = document
            .descendants()
            .find(|&node| named(node, "rootfile"))
            .and_then(|node| node.attribute("full-path"))
            .ok_or_else(|| invalid("MXL container has no score rootfile"))?;
        return read_xml(archive.by_name(rootfile)?, MAX_XML_BYTES);
    }
    read_xml(file, MAX_XML_BYTES)
}

#[derive(Clone, Copy)]
struct Tempo {
    beat: f64,
    bpm: f64,
}

fn direction_tempo(direction: Element<'_, '_>) -> Result<Option<f64>> {
    if let Some(value) = child(direction, "sound").and_then(|sound| sound.attribute("tempo")) {
        return Ok(Some(number(value, "tempo")?));
    }
    let Some(metronome) = direction
        .children()
        .filter(|&node| named(node, "direction-type"))
        .find_map(|node| child(node, "metronome"))
    else {
        return Ok(None);
    };
    let Some(value) = text(metronome, "per-minute") else {
        return Ok(None);
    };
    let units = match text(metronome, "beat-unit") {
        Some("whole") => 4.0,
        Some("half") => 2.0,
        Some("quarter") => 1.0,
        Some("eighth") => 0.5,
        Some("16th") => 0.25,
        Some("32nd") => 0.125,
        _ => return Err(invalid("unsupported MusicXML metronome beat unit")),
    };
    let dots = metronome
        .children()
        .filter(|&node| named(node, "beat-unit-dot"))
        .count();
    Ok(Some(
        number(value, "tempo")? * units * (2.0 - 2.0_f64.powf(-(dots as f64))),
    ))
}

fn verse_id<'a>(lyric: Element<'a, '_>) -> &'a str {
    lyric
        .attribute("number")
        .or_else(|| lyric.attribute("name"))
        .unwrap_or("1")
}

/// One lyric-bearing part, staff, voice, and verse in a MusicXML score.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongLine {
    pub part_id: String,
    pub part_name: String,
    pub voice: String,
    pub staff: String,
    pub verse: String,
}

impl SongLine {
    /// Select this exact line when planning a vocal render.
    pub fn options(&self) -> SongOptions {
        SongOptions {
            part: Some(self.part_id.clone()),
            verse: Some(self.verse.clone()),
            voice: Some(self.voice.clone()),
            staff: Some(self.staff.clone()),
            ..SongOptions::default()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct LyricLine<'a, 'i> {
    part: Element<'a, 'i>,
    id: &'a str,
    name: &'a str,
    voice: &'a str,
    staff: &'a str,
    verse: &'a str,
}

fn lyric_lines<'a, 'i>(root: Element<'a, 'i>) -> Vec<LyricLine<'a, 'i>> {
    let names = child(root, "part-list");
    let mut seen = HashSet::new();
    let mut lines = Vec::new();
    for part in root.children().filter(|&node| named(node, "part")) {
        let id = part.attribute("id").unwrap_or("");
        let name = names
            .and_then(|list| {
                list.children()
                    .find(|node| node.attribute("id") == Some(id))
            })
            .and_then(|node| text(node, "part-name"))
            .filter(|name| !name.is_empty())
            .unwrap_or(id);
        for note in part.descendants().filter(|&node| named(node, "note")) {
            let voice = text(note, "voice").unwrap_or("1");
            let staff = text(note, "staff").unwrap_or("1");
            for lyric in note
                .children()
                .filter(|&node| named(node, "lyric") && child(node, "text").is_some())
            {
                let line = LyricLine {
                    part,
                    id,
                    name,
                    voice,
                    staff,
                    verse: verse_id(lyric),
                };
                if seen.insert(line) {
                    lines.push(line);
                }
            }
        }
    }
    lines
}

/// List the vocal lines available for selection in a MusicXML or MXL score.
pub fn song_lines(path: impl AsRef<Path>) -> Result<Vec<SongLine>> {
    let xml = score_xml(path.as_ref())?;
    let document = score_document(&xml)?;
    Ok(lyric_lines(document.root_element())
        .into_iter()
        .map(|line| SongLine {
            part_id: line.id.to_owned(),
            part_name: line.name.to_owned(),
            voice: line.voice.to_owned(),
            staff: line.staff.to_owned(),
            verse: line.verse.to_owned(),
        })
        .collect())
}

fn select<'a, 'i>(root: Element<'a, 'i>, options: &SongOptions) -> Result<LyricLine<'a, 'i>> {
    let lines = lyric_lines(root);
    let part_is_id = options
        .part
        .as_deref()
        .is_some_and(|part| lines.iter().any(|line| line.id == part));
    let mut candidates = lines.into_iter().filter(|line| {
        options.part.as_deref().is_none_or(|part| {
            if part_is_id {
                part == line.id
            } else {
                part == line.name
            }
        }) && options
            .voice
            .as_deref()
            .is_none_or(|voice| voice == line.voice)
            && options
                .staff
                .as_deref()
                .is_none_or(|staff| staff == line.staff)
            && options
                .verse
                .as_deref()
                .is_none_or(|verse| verse == line.verse)
    });
    let Some(mut selected) = candidates.next() else {
        return Err(invalid(
            "no embedded lyrics match the selected MusicXML part, staff, voice and verse",
        ));
    };
    for line in candidates {
        if (line.part, line.voice, line.staff) != (selected.part, selected.voice, selected.staff) {
            return Err(invalid(
                "multiple lyric-bearing lines; select a MusicXML part, staff or voice",
            ));
        }
        if line.verse == "1" {
            selected = line;
        }
    }
    Ok(selected)
}

#[derive(Clone)]
struct Lyric {
    text: String,
    syllabic: String,
    extend: Option<String>,
}

impl Lyric {
    fn from_xml(note: Element<'_, '_>, verse: &str) -> Option<Self> {
        let node = note
            .children()
            .find(|&node| named(node, "lyric") && verse_id(node) == verse)?;
        let text = node
            .children()
            .filter(|&node| named(node, "text"))
            .filter_map(|node| node.text())
            .collect::<Vec<_>>()
            .join(" ");
        Some(Self {
            text,
            syllabic: self::text(node, "syllabic").unwrap_or("single").to_owned(),
            extend: child(node, "extend")
                .map(|el| el.attribute("type").unwrap_or("start").to_owned()),
        })
    }
}

struct Note {
    start: f64,
    end: f64,
    midi: f64,
    lyric: Option<Lyric>,
    tied_from_previous: bool,
}

#[derive(Default)]
struct Line {
    notes: Vec<Note>,
    tempos: Vec<Tempo>,
    dynamics: Vec<DynamicEvent>,
    beats: f64,
}

struct DynamicEvent {
    beat: f64,
    kind: DynamicKind,
}

enum DynamicKind {
    Level(f64),
    Wedge { number: String, change: Option<f64> },
}

fn collect_dynamics(
    events: &mut Vec<DynamicEvent>,
    node: Element<'_, '_>,
    beat: f64,
) -> Result<()> {
    let sound = if named(node, "sound") {
        Some(node)
    } else {
        child(node, "sound")
    };
    let level = if let Some(value) = sound.and_then(|s| s.attribute("dynamics")) {
        Some(
            20.0 * (number(value, "dynamics")? / 100.0)
                .clamp(0.03, 2.0)
                .log10(),
        )
    } else {
        node.children()
            .filter(|&node| named(node, "direction-type"))
            .filter_map(|node| child(node, "dynamics"))
            .flat_map(|node| node.children().filter(Node::is_element))
            .find_map(|mark| match mark.tag_name().name() {
                "ppp" => Some(-16.0),
                "pp" => Some(-12.0),
                "p" => Some(-8.0),
                "mp" => Some(-4.0),
                "mf" => Some(-1.5),
                "f" => Some(2.5),
                "ff" => Some(5.0),
                "fff" => Some(7.0),
                _ => None,
            })
    };
    if let Some(db) = level {
        events.push(DynamicEvent {
            beat,
            kind: DynamicKind::Level(db),
        });
    }
    for wedge in node
        .children()
        .filter(|&node| named(node, "direction-type"))
        .filter_map(|node| child(node, "wedge"))
    {
        let change = match wedge.attribute("type") {
            Some("crescendo") => Some(5.0),
            Some("diminuendo") => Some(-5.0),
            Some("stop") => None,
            _ => continue,
        };
        events.push(DynamicEvent {
            beat,
            kind: DynamicKind::Wedge {
                number: wedge.attribute("number").unwrap_or("1").to_owned(),
                change,
            },
        });
    }
    Ok(())
}

fn pitch(note: Element<'_, '_>, transpose: f64) -> Result<f64> {
    let pitch = child(note, "pitch")
        .ok_or_else(|| invalid("vocal notes must have a pitched MusicXML note"))?;
    let step = match text(pitch, "step") {
        Some("C") => 0.0,
        Some("D") => 2.0,
        Some("E") => 4.0,
        Some("F") => 5.0,
        Some("G") => 7.0,
        Some("A") => 9.0,
        Some("B") => 11.0,
        _ => return Err(invalid("missing or invalid MusicXML pitch step")),
    };
    let octave = number(
        text(pitch, "octave").ok_or_else(|| invalid("missing MusicXML octave"))?,
        "octave",
    )?;
    let alter = number(text(pitch, "alter").unwrap_or("0"), "pitch alteration")?;
    let midi = (octave + 1.0) * 12.0 + step + alter + transpose;
    if !(0.0..=127.0).contains(&midi) {
        return Err(invalid("MusicXML pitch is outside MIDI note range"));
    }
    Ok(midi)
}

fn parse_line(
    part: Element<'_, '_>,
    selection: Option<(&str, &str, &str)>,
    expression: bool,
) -> Result<Line> {
    let mut line = Line::default();
    let mut divisions = 1.0;
    let mut transpose = 0.0;
    for measure in part.children().filter(|&node| named(node, "measure")) {
        let mut cursor = line.beats;
        let mut furthest = cursor;
        let mut last_start = cursor;
        for node in measure.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "attributes" => {
                    if let Some(value) = text(node, "divisions") {
                        divisions = number(value, "divisions")?;
                        if divisions <= 0.0 {
                            return Err(invalid("MusicXML divisions must be positive"));
                        }
                    }
                    if let Some(change) =
                        node.children()
                            .filter(|&el| named(el, "transpose"))
                            .find(|el| {
                                el.attribute("number").is_none_or(|n| {
                                    selection.is_some_and(|(_, staff, _)| n == staff)
                                })
                            })
                    {
                        transpose =
                            number(text(change, "chromatic").unwrap_or("0"), "transposition")?
                                + 12.0
                                    * number(
                                        text(change, "octave-change").unwrap_or("0"),
                                        "octave change",
                                    )?;
                    }
                }
                "direction" => {
                    let bpm = direction_tempo(node)?;
                    let dynamic_direction = expression
                        && selection.is_some_and(|(voice, staff, _)| {
                            text(node, "voice").is_none_or(|value| value == voice)
                                && text(node, "staff").is_none_or(|value| value == staff)
                        })
                        && (child(node, "sound")
                            .is_some_and(|sound| sound.attribute("dynamics").is_some())
                            || node
                                .children()
                                .filter(|&node| named(node, "direction-type"))
                                .any(|node| {
                                    child(node, "dynamics").is_some()
                                        || child(node, "wedge").is_some()
                                }));
                    if bpm.is_some() || dynamic_direction {
                        // An offset on a direction applies to playback unless it explicitly says otherwise.
                        let offset = child(node, "offset")
                            .filter(|el| el.attribute("sound") != Some("no"))
                            .and_then(|el| el.text())
                            .unwrap_or("0");
                        let beat =
                            (cursor + number(offset, "direction offset")? / divisions).max(0.0);
                        if let Some(bpm) = bpm {
                            line.tempos.push(Tempo { beat, bpm });
                        }
                        if dynamic_direction {
                            collect_dynamics(&mut line.dynamics, node, beat)?;
                        }
                    }
                }
                "sound" => {
                    if let Some(value) = node.attribute("tempo") {
                        line.tempos.push(Tempo {
                            beat: cursor,
                            bpm: number(value, "tempo")?,
                        });
                    }
                    if expression && selection.is_some() {
                        collect_dynamics(&mut line.dynamics, node, cursor)?;
                    }
                }
                "note" | "backup" | "forward" => {
                    let tag = node.tag_name().name();
                    if tag == "note" && child(node, "grace").is_some() {
                        continue;
                    }
                    let value = text(node, "duration")
                        .ok_or_else(|| invalid(format!("missing MusicXML {tag} duration")))?;
                    let duration = number(value, "duration")? / divisions;
                    if !duration.is_finite() || duration <= 0.0 {
                        return Err(invalid("MusicXML duration must be positive"));
                    }
                    if tag == "backup" {
                        cursor -= duration;
                        if cursor < line.beats - EPSILON {
                            return Err(invalid("MusicXML backup crosses the measure start"));
                        }
                        cursor = cursor.max(line.beats);
                        continue;
                    }
                    let chord = child(node, "chord").is_some();
                    let start = if chord { last_start } else { cursor };
                    let end = start + duration;
                    if !chord {
                        cursor = end;
                        last_start = start;
                    }
                    furthest = furthest.max(end);
                    let Some((voice, staff, verse)) = selection else {
                        continue;
                    };
                    if tag != "note"
                        || child(node, "rest").is_some()
                        || child(node, "cue").is_some()
                        || text(node, "voice").unwrap_or("1") != voice
                        || text(node, "staff").unwrap_or("1") != staff
                    {
                        continue;
                    }
                    if chord {
                        return Err(invalid("selected MusicXML vocal line has a chord"));
                    }
                    let tied_from_previous = node
                        .children()
                        .any(|el| named(el, "tie") && el.attribute("type") == Some("stop"))
                        || child(node, "notations").is_some_and(|notations| {
                            notations.children().any(|el| {
                                named(el, "tied")
                                    && matches!(el.attribute("type"), Some("stop" | "continue"))
                            })
                        });
                    line.notes.push(Note {
                        start,
                        end,
                        midi: pitch(node, transpose)?,
                        lyric: Lyric::from_xml(node, verse),
                        tied_from_previous,
                    });
                }
                _ => {}
            }
        }
        line.beats = furthest;
    }
    Ok(line)
}

struct Clock(Vec<(f64, f64, f64)>);

impl Clock {
    fn new(mut changes: Vec<Tempo>, default: f64) -> Result<Self> {
        changes.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        let mut points = vec![(0.0, 0.0, 60.0 / default)];
        for Tempo { beat, bpm } in changes {
            if bpm <= 0.0 || !beat.is_finite() || !bpm.is_finite() {
                return Err(invalid(
                    "MusicXML tempo and position must be finite with positive tempo",
                ));
            }
            let (last, time, ratio) = points[points.len() - 1];
            let seconds = time + (beat - last) * ratio;
            if beat == last {
                points.pop();
            }
            points.push((beat, seconds, 60.0 / bpm));
        }
        Ok(Self(points))
    }

    fn time(&self, beat: f64) -> f64 {
        let index = self
            .0
            .partition_point(|&(start, _, _)| start <= beat)
            .saturating_sub(1);
        let (start, time, ratio) = self.0[index];
        time + (beat - start) * ratio
    }
}

fn dynamics_track(mut events: Vec<DynamicEvent>, clock: &Clock) -> Vec<DynamicPoint> {
    if events.is_empty() {
        return Vec::new();
    }
    events.sort_by(|a, b| a.beat.total_cmp(&b.beat));
    let mut points = vec![DynamicPoint {
        time: 0.0,
        db: 0.0,
        ramp: false,
    }];
    let mut active = None;
    let mut level = 0.0;
    for event in &events {
        let (db, ramp) = match &event.kind {
            DynamicKind::Level(db) => (*db, false),
            DynamicKind::Wedge {
                number,
                change: Some(change),
            } => {
                active = Some((number, *change));
                (level, false)
            }
            DynamicKind::Wedge {
                number,
                change: None,
            } => {
                let Some((_, change)) = active.take_if(|(id, _)| *id == number) else {
                    continue;
                };
                let explicit = events
                    .iter()
                    .skip(events.partition_point(|e| e.beat < event.beat))
                    .take_while(|e| e.beat == event.beat)
                    .find_map(|e| match e.kind {
                        DynamicKind::Level(db) => Some(db),
                        _ => None,
                    });
                (explicit.unwrap_or((level + change).clamp(-20.0, 8.0)), true)
            }
        };
        let time = clock.time(event.beat);
        let last = points.last_mut().unwrap();
        if last.time == time {
            last.db = db;
            last.ramp |= ramp;
        } else {
            points.push(DynamicPoint { time, db, ramp });
        }
        level = db;
    }
    points
}

fn distribute_fitted(plan: &mut Plan, sounds: &[Sound], start: f64, end: f64) {
    if sounds.is_empty() {
        return;
    }
    let budget = end - start;
    let settings: Vec<_> = sounds
        .iter()
        .enumerate()
        .map(|(index, sound)| {
            let (floor, flexibility) = if sound.is_nucleus() {
                (0.030, 8.0)
            } else {
                (0.008, 1.0)
            };
            (preferred_duration(sounds, index), floor, flexibility)
        })
        .collect();
    let total_floor: f64 = settings.iter().map(|(_, floor, _)| *floor).sum();
    let floor_scale = (0.9 * budget / total_floor).min(1.0);
    // Project preferred durations onto the available interval with per-phone
    // floors. Vowels absorb most of the stretch in a long note.
    let projected = |prior: f64, floor: f64, flexibility: f64, shift: f64| {
        (prior + flexibility * shift).max(floor * floor_scale)
    };
    let (mut low, mut high) = (-0.260, budget);
    for _ in 0..44 {
        let mid = (low + high) * 0.5;
        let sum: f64 = settings
            .iter()
            .map(|&(p, f, w)| projected(p, f, w, mid))
            .sum();
        if sum > budget {
            high = mid;
        } else {
            low = mid;
        }
    }
    let shift = (low + high) * 0.5;
    let mut cursor = start;
    for (index, (&sound, (p, f, w))) in sounds.iter().zip(settings).enumerate() {
        let boundary = if index + 1 == sounds.len() {
            end
        } else {
            cursor + projected(p, f, w, shift)
        };
        plan.phones.push(Phone {
            symbol: sound.symbol.into(),
            start: cursor,
            end: boundary,
        });
        cursor = boundary;
    }
}

struct Syllable {
    lyric: Lyric,
    notes: Vec<Note>,
}

fn syllables(notes: Vec<Note>) -> Result<Vec<Syllable>> {
    let mut syllables: Vec<Syllable> = Vec::new();
    let mut extending = false;
    let mut previous_end = 0.0;
    for note in notes {
        if note.start < previous_end - EPSILON {
            return Err(invalid(
                "selected MusicXML vocal line has overlapping notes",
            ));
        }
        let contiguous = (previous_end - note.start).abs() < EPSILON;
        previous_end = note.end;
        let lyric = note.lyric.as_ref();
        let explicit_extender = lyric.and_then(|l| l.extend.as_deref());
        if let Some(lyric) = lyric.filter(|l| !l.text.trim().is_empty()) {
            extending = matches!(lyric.extend.as_deref(), Some("start" | "continue"));
            syllables.push(Syllable {
                lyric: lyric.clone(),
                notes: vec![note],
            });
        } else if contiguous
            && (note.tied_from_previous || extending || explicit_extender.is_some())
        {
            let stop = explicit_extender == Some("stop");
            let has_extender = explicit_extender.is_some();
            if let Some(last) = syllables
                .last_mut()
                .filter(|last| (last.notes.last().unwrap().end - note.start).abs() < EPSILON)
            {
                last.notes.push(note);
            }
            extending = !stop && (extending || has_extender);
        } else {
            extending = false;
        }
    }
    Ok(syllables)
}

fn add_syllable(
    plan: &mut Plan,
    syllable: &Syllable,
    sounds: &[Sound],
    clock: &Clock,
    expressive: bool,
) -> Result<()> {
    let first = &syllable.notes[0];
    let last = syllable.notes.last().unwrap();
    let start = clock.time(first.start);
    let end = clock.time(last.end);
    if !end.is_finite() || end - start < 1e-6 {
        return Err(invalid(
            "MusicXML vocal note duration is too short to render",
        ));
    }
    let first_length = clock.time(first.end) - start;
    let last_length = end - clock.time(last.start);
    let first_nucleus = sounds.iter().position(|sound| sound.is_nucleus());
    let last_nucleus = sounds.iter().rposition(|sound| sound.is_nucleus());
    if let (Some(first), Some(last)) = (first_nucleus, last_nucleus) {
        let onset = &sounds[..first];
        let coda = &sounds[last + 1..];
        let duration = |index: usize| {
            if expressive {
                preferred_duration(sounds, index)
            } else {
                weight(sounds[index])
            }
        };
        let lead = (0..first)
            .map(duration)
            .sum::<f64>()
            .min(first_length * 0.32)
            .min(0.15);
        let tail = (last + 1..sounds.len())
            .map(duration)
            .sum::<f64>()
            .min(last_length * 0.30)
            .min(0.14);
        // Singers start onset consonants ahead of the beat so the vowel
        // lands on it. Borrow from a rest or up to half the previous phone.
        let earliest = plan.phones.last().map_or(0.0, |phone| {
            if phone.end > start - EPSILON {
                let halfway = (phone.start + phone.end) * 0.5;
                if expressive {
                    let minimum = if is_nucleus(&phone.symbol) {
                        0.030
                    } else {
                        0.008
                    };
                    halfway.max((phone.start + minimum).min(phone.end))
                } else {
                    halfway
                }
            } else {
                phone.end
            }
        });
        let early = (lead * if expressive { 1.0 } else { 0.6 })
            .min(start - earliest)
            .max(0.0);
        if let Some(phone) = plan.phones.last_mut()
            && phone.end > start - early
        {
            phone.end = start - early;
        }
        let onset_start = start - early;
        let allocate = if expressive {
            distribute_fitted
        } else {
            distribute
        };
        allocate(plan, onset, onset_start, onset_start + lead);
        allocate(plan, &sounds[first..=last], onset_start + lead, end - tail);
        allocate(plan, coda, end - tail, end);
    } else if expressive {
        distribute_fitted(plan, sounds, start, end);
    } else {
        distribute(plan, sounds, start, end);
    }
    for note in &syllable.notes {
        let time = clock.time(note.start);
        let note_end = clock.time(note.end);
        let hz = midi_hz(note.midi);
        // Hold each pitch. `add_pitch` glides into each change of note.
        add_pitch(plan, time, hz);
        add_pitch(plan, note_end, hz);
    }
    plan.cues.push(Cue {
        text: syllable.lyric.text.clone(),
        start,
        end,
    });
    Ok(())
}

/// Seconds of portamento into each change of note.
const GLIDE: f64 = 0.05;

fn add_pitch(plan: &mut Plan, time: f64, hz: f64) {
    let previous = plan
        .pitch
        .len()
        .checked_sub(2)
        .map(|index| plan.pitch[index].time);
    if let Some(last) = plan.pitch.last_mut()
        && (last.time - time).abs() < 1e-9
    {
        if last.hz == hz {
            return;
        }
        // Hold the previous pitch, then glide into the new note so it
        // arrives on the beat.
        if let Some(previous) = previous {
            last.time = (time - GLIDE).max((previous + time) * 0.5);
        } else if time > 0.0 {
            last.time = (time - 0.0001).max(0.0);
        } else {
            last.hz = hz;
            return;
        }
    }
    plan.pitch.push(Pitch { time, hz });
}

fn schedule(
    plan: &mut Plan,
    line: &[Syllable],
    clock: &Clock,
    pronunciations: &Pronunciations,
    expressive: bool,
) -> Result<()> {
    let mut groups = line.iter();
    while let Some(first) = groups.next() {
        let mut group = vec![first];
        match first.lyric.syllabic.as_str() {
            "single" => {}
            "begin" => loop {
                let next = groups
                    .next()
                    .ok_or_else(|| invalid("unfinished MusicXML lyric word"))?;
                group.push(next);
                match next.lyric.syllabic.as_str() {
                    "middle" => {}
                    "end" => break,
                    _ => return Err(invalid("expected middle or end of MusicXML lyric word")),
                }
            },
            _ => return Err(invalid("MusicXML lyric starts in the middle of a word")),
        }
        let spellings: Vec<_> = group.iter().map(|s| s.lyric.text.trim()).collect();
        let word = if group.len() == 1 {
            spellings[0].to_owned()
        } else {
            spellings.concat()
        };
        let phonemes = lyric_syllables(&word, &spellings, pronunciations)?;
        for (syllable, sounds) in group.into_iter().zip(phonemes) {
            if sounds.is_empty() {
                return Err(invalid(format!("empty pronunciation for lyric {word:?}")));
            }
            add_syllable(plan, syllable, &sounds, clock, expressive)?;
        }
    }
    Ok(())
}

fn score_document(xml: &str) -> Result<Document<'_>> {
    // MusicXML exports may declare a DOCTYPE. roxmltree never fetches external entities.
    let document = Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            nodes_limit: 1_000_000,
        },
    )?;
    if !named(document.root_element(), "score-partwise") {
        return Err(invalid("expected a score-partwise MusicXML document"));
    }
    Ok(document)
}

/// Read lyrics and performance timing from a MusicXML or compressed MXL score.
pub fn plan_song(
    path: impl AsRef<Path>,
    options: &SongOptions,
    pronunciations: &Pronunciations,
) -> Result<Plan> {
    Ok(plan_score(path.as_ref(), options, pronunciations, false)?.plan)
}

/// Plan a scored vocal with contextual syllable timing and score expression.
pub fn plan_expressive_song(
    path: impl AsRef<Path>,
    options: &SongOptions,
    pronunciations: &Pronunciations,
) -> Result<Performance> {
    plan_score(path.as_ref(), options, pronunciations, true)
}

fn plan_score(
    path: &Path,
    options: &SongOptions,
    pronunciations: &Pronunciations,
    expressive: bool,
) -> Result<Performance> {
    let xml = score_xml(path)?;
    plan_score_xml(&xml, options, pronunciations, expressive)
}

fn plan_score_xml(
    xml: &str,
    options: &SongOptions,
    pronunciations: &Pronunciations,
    expressive: bool,
) -> Result<Performance> {
    let document = score_document(xml)?;
    let root = document.root_element();
    let LyricLine {
        part,
        voice,
        staff,
        verse,
        ..
    } = select(root, options)?;
    let conductor = root.children().find(|&node| named(node, "part")).unwrap();
    let line = parse_line(part, Some((voice, staff, verse)), expressive)?;
    let mut tempos = if conductor != part {
        parse_line(conductor, None, false)?.tempos
    } else {
        Vec::new()
    };
    tempos.extend(line.tempos);
    let default = options.default_bpm.unwrap_or(120.0);
    if !default.is_finite() || default <= 0.0 {
        return Err(invalid("default tempo must be positive and finite"));
    }
    let clock = Clock::new(tempos, default)?;
    let syllables = syllables(line.notes)?;
    let mut plan = Plan {
        duration: clock.time(line.beats),
        ..Plan::default()
    };
    schedule(&mut plan, &syllables, &clock, pronunciations, expressive)?;
    let notes = expressive.then(|| {
        let mut notes: Vec<SungNote> = Vec::new();
        let mut last_midi = None;
        for note in syllables.iter().flat_map(|syllable| &syllable.notes) {
            let start = clock.time(note.start);
            let end = clock.time(note.end);
            if note.tied_from_previous
                && last_midi == Some(note.midi)
                && let Some(previous) = notes.last_mut()
                && (previous.end - start).abs() < EPSILON
            {
                previous.end = end;
            } else {
                notes.push(SungNote { start, end });
            }
            last_midi = Some(note.midi);
        }
        notes
    });
    Ok(Performance {
        plan,
        accents: Vec::new(),
        notes,
        dynamics: dynamics_track(line.dynamics, &clock),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SpeechArticulation, Voice, render_performance};

    #[test]
    fn tied_note_keeps_one_vibrato_window_and_renders_the_crescendo() {
        let xml = r#"<score-partwise>
          <part-list><score-part id="P1"><part-name>Voice</part-name></score-part></part-list>
          <part id="P1"><measure number="1">
          <direction><direction-type><dynamics><p/></dynamics></direction-type></direction>
          <direction><direction-type><wedge type="crescendo"/></direction-type></direction>
          <note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration>
            <tie type="start"/><lyric><syllabic>single</syllabic><text>ah</text></lyric></note>
          <note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration><tie type="stop"/></note>
          <direction><direction-type><wedge type="stop"/></direction-type></direction>
          </measure></part></score-partwise>"#;
        let options = SongOptions::default();
        let pronunciations = Pronunciations::default();
        let song = plan_score_xml(xml, &options, &pronunciations, true).unwrap();
        let notes = song.notes.as_ref().unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!((notes[0].start, notes[0].end), (0.0, 2.0));
        assert_eq!(song.dynamic_db(1.0, &mut 0), -5.5);
        let audio =
            render_performance(&song, Voice::robot(), 16_000, SpeechArticulation::Connected)
                .unwrap();
        let power = |slice: &[f32]| slice.iter().map(|x| x * x).sum::<f32>();
        assert!(power(&audio.samples[24_000..28_000]) > 1.6 * power(&audio.samples[4000..8000]));
    }
}
