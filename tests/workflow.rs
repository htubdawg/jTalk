use jtalk::{
    Character, Cue, Mood, PHONE_SYMBOLS, PHONE_VARIANTS, PersonKind, Phone, Pitch, Plan,
    Pronunciations, RenderInput, RenderOptions, SpeechArticulation, SpeechDelivery,
    SpeechPlanOptions, SpeechProsody, SpeechTiming, Voice, plan_expressive_speech, plan_speech,
    plan_speech_with_options, plan_speech_with_prosody, pronounce, render, render_clean,
    render_noise, render_performance, render_with_articulation, render_with_delivery,
    render_with_options, write_wav,
};
#[cfg(feature = "musicxml")]
use jtalk::{SongOptions, plan_expressive_song, plan_song, render_singing, song_lines};

#[test]
fn whisper_is_aperiodic_and_shout_projects_at_the_same_base_pitch() {
    let rate = 48_000;
    let plan = Plan {
        phones: vec![Phone {
            symbol: "AA".into(),
            start: 0.0,
            end: 0.5,
        }],
        duration: 0.5,
        ..Plan::default()
    };
    let voice = Voice {
        speech_hz: 125.0,
        ..Voice::robot()
    };
    let render_delivery = |voice, delivery| {
        render_with_delivery(
            RenderInput::Speech(&plan),
            voice,
            rate,
            RenderOptions::default(),
            delivery,
        )
        .unwrap()
    };
    let normal = render_delivery(voice, SpeechDelivery::Normal);
    let whisper = render_delivery(voice, SpeechDelivery::Whisper);
    let shout = render_delivery(voice, SpeechDelivery::Shout);
    let correlation = |samples: &[f32], delay| {
        let middle = &samples[4800..19_200];
        let left = &middle[..middle.len() - delay];
        let right = &middle[delay..];
        let power = |signal: &[f32]| signal.iter().map(|v| v * v).sum::<f32>();
        let product: f32 = left.iter().zip(right).map(|(a, b)| a * b).sum();
        product / (power(left) * power(right)).sqrt()
    };
    assert!(correlation(&normal.samples, 384) > 0.99);
    assert!(correlation(&whisper.samples, 384).abs() < 0.5);
    assert!(correlation(&shout.samples, 384) > 0.99);
    let mut split = plan.clone();
    split.phones[0].end = 0.25;
    split.phones.push(Phone {
        symbol: "AA".into(),
        start: 0.25,
        end: 0.5,
    });
    let split_shout = render_with_delivery(
        RenderInput::Speech(&split),
        voice,
        rate,
        RenderOptions::default(),
        SpeechDelivery::Shout,
    )
    .unwrap();
    assert!(
        split_shout.samples == shout.samples,
        "splitting a held vowel should leave shout effort continuous"
    );
    assert!(shout.samples.iter().all(|sample| sample.abs() < 0.721));
    let higher_pitch = Voice {
        speech_hz: 190.0,
        ..voice
    };
    assert_eq!(
        render_delivery(higher_pitch, SpeechDelivery::Whisper).samples,
        whisper.samples
    );
}

#[test]
fn shouted_k_release_flows_into_h_across_a_contiguous_join() {
    let rate = 48_000;
    let mut plan = Plan {
        phones: [("K", 0.0, 0.052), ("HH", 0.052, 0.097), ("IY", 0.097, 0.26)]
            .into_iter()
            .map(|(symbol, start, end)| Phone {
                symbol: symbol.into(),
                start,
                end,
            })
            .collect(),
        duration: 0.26,
        ..Plan::default()
    };
    let render_join = |plan: &Plan, articulation| {
        render_with_delivery(
            RenderInput::Speech(plan),
            Voice {
                gain: 0.4,
                ..Voice::robot()
            },
            rate,
            RenderOptions {
                articulation,
                ..RenderOptions::default()
            },
            SpeechDelivery::Shout,
        )
        .unwrap()
        .samples
    };
    let classic = render_join(&plan, SpeechArticulation::Classic);
    let connected = render_join(&plan, SpeechArticulation::Connected);
    assert_eq!(classic.len(), connected.len());
    let join_power = |samples: &[f32]| {
        // A 4 ms window centered on the unchanged K/H boundary.
        samples[2400..2592]
            .iter()
            .map(|sample| sample * sample)
            .sum::<f32>()
    };
    assert!(join_power(&connected) > 1.3 * join_power(&classic));

    // A phrase break between K and H retains the separate gestures.
    for phone in &mut plan.phones[1..] {
        phone.start += 0.06;
        phone.end += 0.06;
    }
    plan.duration += 0.06;
    assert!(
        render_join(&plan, SpeechArticulation::Classic)
            == render_join(&plan, SpeechArticulation::Connected)
    );
}

#[test]
fn shouted_b_carries_nasal_voicing_from_contiguous_m() {
    let rate = 48_000;
    let mut plan = Plan {
        phones: [("M", 0.0, 0.08), ("B", 0.08, 0.13), ("AA", 0.13, 0.30)]
            .into_iter()
            .map(|(symbol, start, end)| Phone {
                symbol: symbol.into(),
                start,
                end,
            })
            .collect(),
        duration: 0.30,
        ..Plan::default()
    };
    let render_join = |plan: &Plan, articulation| {
        render_with_delivery(
            RenderInput::Speech(plan),
            Voice::robot(),
            rate,
            RenderOptions {
                articulation,
                ..RenderOptions::default()
            },
            SpeechDelivery::Shout,
        )
        .unwrap()
        .samples
    };
    let classic = render_join(&plan, SpeechArticulation::Classic);
    let connected = render_join(&plan, SpeechArticulation::Connected);
    let ratio = |samples: &[f32]| {
        let power = |window: &[f32]| window.iter().map(|v| v * v).sum::<f32>();
        power(&samples[4080..4800]) / power(&samples[7200..7920])
    };
    assert!(ratio(&connected) > 2.0 * ratio(&classic));

    for phone in &mut plan.phones[1..] {
        phone.start += 0.06;
        phone.end += 0.06;
    }
    plan.duration += 0.06;
    assert!(
        render_join(&plan, SpeechArticulation::Classic)
            == render_join(&plan, SpeechArticulation::Connected)
    );
}

#[test]
fn whisper_carries_low_airflow_through_a_nasal() {
    let rate = 48_000;
    let plan = Plan {
        phones: [("AA", 0.0, 0.16), ("M", 0.16, 0.25), ("AA", 0.25, 0.45)]
            .into_iter()
            .map(|(symbol, start, end)| Phone {
                symbol: symbol.into(),
                start,
                end,
            })
            .collect(),
        duration: 0.45,
        ..Plan::default()
    };
    let whisper = render_with_delivery(
        RenderInput::Speech(&plan),
        Voice::robot(),
        rate,
        RenderOptions::default(),
        SpeechDelivery::Whisper,
    )
    .unwrap();
    let power = |window: &[f32]| window.iter().map(|v| v * v).sum::<f32>();
    let vowel = power(&whisper.samples[3360..4800]);
    let nasal = power(&whisper.samples[9600..11_040]);
    let ratio = nasal / vowel;
    assert!(
        (0.015..0.50).contains(&ratio),
        "nasal-to-vowel power {ratio}"
    );
}

#[test]
fn oversampling_reduces_foldback_without_moving_cues() {
    let rate = 24_000;
    let plan = Plan {
        phones: vec![Phone {
            symbol: "IY".into(),
            start: 0.0,
            end: 1.33125,
        }],
        cues: vec![Cue {
            text: "ee".into(),
            start: 0.0,
            end: 1.33125,
        }],
        duration: 1.33125,
        ..Plan::default()
    };
    let voice = Voice {
        speech_hz: 517.0,
        gain: 0.35,
        ..Voice::robot()
    };
    let direct = render(&plan, voice, rate).unwrap();
    let filtered = render_with_options(
        RenderInput::Speech(&plan),
        voice,
        rate,
        RenderOptions {
            oversample: true,
            ..RenderOptions::default()
        },
    )
    .unwrap();
    assert_eq!(filtered.samples.len(), direct.samples.len());
    assert_eq!(filtered.cues, plan.cues);
    assert_eq!(filtered.sample_rate, rate);
    let alias_ratio = |audio: &[f32]| {
        let power = |hz: f64| {
            let angle = std::f64::consts::TAU * hz / f64::from(rate);
            let (sine, cosine) = audio[4800..28_800].iter().enumerate().fold(
                (0.0, 0.0),
                |(s, c), (index, sample)| {
                    let (sin, cos) = (angle * index as f64).sin_cos();
                    (s + f64::from(*sample) * sin, c + f64::from(*sample) * cos)
                },
            );
            sine * sine + cosine * cosine
        };
        // Harmonics 41 and 42 fold back to 2803 and 2286 Hz at 24 kHz.
        (power(2803.0) + power(2286.0)) / power(2068.0)
    };
    assert!(alias_ratio(&filtered.samples) < alias_ratio(&direct.samples) * 0.25);
}

#[test]
fn oversampling_validates_pitch_at_the_output_rate() {
    let mut plan = Plan {
        pitch: vec![Pitch {
            time: 0.0,
            hz: 10_000.0,
        }],
        duration: 0.005,
        ..Plan::default()
    };
    let options = RenderOptions {
        oversample: true,
        ..RenderOptions::default()
    };
    assert!(
        render_with_options(RenderInput::Singing(&plan), Voice::robot(), 24_000, options).is_err()
    );
    plan.pitch.clear();
    let audio = render_with_options(
        RenderInput::Singing(&plan),
        Voice::robot(),
        192_000,
        options,
    )
    .unwrap();
    assert_eq!(audio.sample_rate, 192_000);
    assert_eq!(audio.samples.len(), 960);
    assert!(audio.samples.iter().all(|&sample| sample == 0.0));
}

#[test]
#[cfg(feature = "musicxml")]
fn musicxml_melisma_is_one_syllable_with_three_pitches() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/stay-with-me.musicxml"
    );
    let lines = song_lines(path).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].part_id, "P1");
    assert_eq!(lines[0].part_name, "Voice");
    assert_eq!(lines[0].verse, "1");
    let plan = plan_song(path, &lines[0].options(), &Pronunciations::default()).unwrap();

    let stay = &plan.cues[0];
    assert_eq!(stay.text, "Stay");
    assert!((stay.start - 0.3).abs() < 1e-8);
    assert!((stay.end - 1.8).abs() < 1e-8);
    assert!((plan.duration - 4.8).abs() < 1e-8);
    let stay_phones: Vec<_> = plan
        .phones
        .iter()
        .filter(|phone| phone.end <= stay.end + 1e-8)
        .map(|phone| phone.symbol.as_str())
        .collect();
    assert_eq!(stay_phones, ["S", "T", "EY"]);
    // Each note holds until 50 ms before the next, then glides into it.
    for (seconds, expected_hz) in [
        (0.3, 261.626),
        (0.85, 261.626),
        (0.9, 293.665),
        (1.15, 293.665),
        (1.2, 329.628),
    ] {
        assert!(plan.pitch.iter().any(|target| {
            (target.time - seconds).abs() < 1e-8 && (target.hz - expected_hz).abs() < 0.001
        }));
    }

    let audio = render_singing(&plan, Voice::robot(), 16_000).unwrap();
    assert_eq!(audio.samples.len(), 76_800);
    // The S of "Stay" starts just ahead of the beat at 0.3 s.
    let onset = plan.phones[0].start;
    assert!(onset < 0.3 && onset > 0.2, "{onset}");
    let silent = (onset * 16_000.0) as usize;
    assert!(audio.samples[..silent].iter().all(|sample| *sample == 0.0));
    let vowel = &audio.samples[9120..12960];
    let harmonic = |hz: f64| {
        let (sin, cos) = vowel
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(sin, cos), (i, sample)| {
                let angle = std::f64::consts::TAU * hz * i as f64 / 16_000.0;
                let window =
                    0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / vowel.len() as f64).cos();
                let value = f64::from(*sample) * window;
                (sin + value * angle.sin(), cos + value * angle.cos())
            });
        sin * sin + cos * cos
    };
    assert!(harmonic(523.251) > 1.8 * harmonic(261.626));
    for (seconds, hz) in [(0.65, 261.626), (1.0, 293.665), (1.4, 329.628)] {
        let start = (seconds * 16_000.0) as usize;
        // Compare with the signal one exact period later, interpolated.
        let period = 16_000.0_f64 / hz;
        let (whole, fraction) = (period as usize, (period.fract()) as f32);
        let error: f32 = (start..start + 800)
            .map(|i| {
                let later = audio.samples[i + whole] * (1.0 - fraction)
                    + audio.samples[i + whole + 1] * fraction;
                (audio.samples[i] - later).powi(2)
            })
            .sum();
        let power: f32 = audio.samples[start..start + 800]
            .iter()
            .map(|value| value * value)
            .sum();
        assert!(power > 0.01 && error < power * 0.1, "{hz} Hz");
    }
}

#[test]
fn dialogue_uses_a_pronunciation_override_and_writes_pcm() {
    let mut custom = Pronunciations::default();
    custom.insert("jtalk", "JH EY1 T AO1 K").unwrap();
    assert_eq!(
        pronounce("jTalk", &custom).unwrap(),
        ["JH", "EY", "T", "AO", "K"]
    );
    let voice = Voice::default();
    let plan = plan_speech("Can you hear jTalk?", voice, 1.0, &custom).unwrap();
    assert_eq!(plan.cues.last().unwrap().text, "jTalk");
    let last_two = &plan.pitch[plan.pitch.len() - 2..];
    assert!(last_two[1].hz > last_two[0].hz);

    let audio = render(&plan, voice, 24_000).unwrap();
    assert_eq!(audio.cues, plan.cues);
    assert!(audio.samples.iter().any(|sample| sample.abs() > 0.02));
    let mut wav = Vec::new();
    write_wav(&audio, &mut wav).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(wav.len(), 44 + 2 * audio.samples.len());
}

#[test]
fn preview_distinguishes_question_types_before_an_unvoiced_coda() {
    let pronunciations = Pronunciations::default();
    let voice = Voice::default();
    for (text, rises) in [
        ("You found the map.", false),
        ("Did you find the map?", true),
        ("Where did you find the map?", false),
    ] {
        let plan =
            plan_speech_with_prosody(text, voice, 1.0, &pronunciations, SpeechProsody::Preview)
                .unwrap();
        let stop = plan.phones.last().unwrap();
        assert_eq!(stop.symbol, "P");
        let vowel = &plan.phones[plan.phones.len() - 2];
        let [prior, boundary, hold] = &plan.pitch[plan.pitch.len() - 3..] else {
            unreachable!();
        };
        assert!(
            boundary.time > vowel.start && boundary.time < stop.start,
            "{text}"
        );
        assert_eq!(hold.time, stop.start);
        assert_eq!(boundary.hz, hold.hz);
        assert_eq!(boundary.hz > prior.hz, rises, "{text}");
        if text.starts_with("Where") {
            let peak = plan
                .pitch
                .iter()
                .max_by(|a, b| a.hz.total_cmp(&b.hz))
                .unwrap();
            assert!(peak.time < plan.cues[0].end);
        }
    }
}

#[test]
fn preview_retains_legacy_scheduling_and_renders_at_speed_extremes() {
    let mut pronunciations = Pronunciations::default();
    pronunciations.insert("jtalk", "JH EY1 T AO1 K").unwrap();
    let voice = Voice::robot();
    for (speed, sample_rate) in [(0.25, 16_000), (4.0, 48_000)] {
        let text = "Go. When we get there, can you hear jTalk?";
        let legacy = plan_speech(text, voice, speed, &pronunciations).unwrap();
        let explicit =
            plan_speech_with_prosody(text, voice, speed, &pronunciations, SpeechProsody::Legacy)
                .unwrap();
        assert_eq!(legacy, explicit);
        let preview =
            plan_speech_with_prosody(text, voice, speed, &pronunciations, SpeechProsody::Preview)
                .unwrap();
        assert_eq!(preview.phones, legacy.phones);
        assert_eq!(preview.cues, legacy.cues);
        assert_eq!(preview.duration, legacy.duration);
        assert_ne!(preview.pitch, legacy.pitch);
        assert!(
            preview
                .pitch
                .windows(2)
                .all(|pair| pair[0].time < pair[1].time)
        );
        let clause_end = preview
            .cues
            .iter()
            .find(|cue| cue.text == "there")
            .unwrap()
            .end;
        let count = preview
            .pitch
            .partition_point(|target| target.time <= clause_end);
        assert!(preview.pitch[count - 2].hz <= preview.pitch[count - 3].hz);
        let audio = render(&preview, voice, sample_rate).unwrap();
        assert!(audio.samples.iter().all(|sample| sample.is_finite()));
        assert_eq!(
            audio.samples,
            render(&preview, voice, sample_rate).unwrap().samples
        );
    }
}

#[test]
fn preview_uses_legacy_for_ambiguous_questions_and_voiceless_phrases() {
    let mut pronunciations = Pronunciations::default();
    pronunciations.insert("hiss", "S").unwrap();
    let voice = Voice::default();
    for text in ["You found the map?", "I wonder where you went?", "Hiss."] {
        let legacy = plan_speech(text, voice, 1.0, &pronunciations).unwrap();
        let preview =
            plan_speech_with_prosody(text, voice, 1.0, &pronunciations, SpeechProsody::Preview)
                .unwrap();
        assert_eq!(preview, legacy, "{text}");
    }
}

#[test]
fn reference_phrase_preview_keeps_comma_endings_and_restarts_in_register() {
    let phrase = include_str!("../examples/reference-phrase.txt").trim();
    let plan = plan_speech_with_prosody(
        phrase,
        Voice::default(),
        1.0,
        &Pronunciations::default(),
        SpeechProsody::Preview,
    )
    .unwrap();
    for word in ["all", "queen", "again"] {
        let cue = plan.cues.iter().find(|cue| cue.text == word).unwrap();
        let count = plan.pitch.partition_point(|target| target.time <= cue.end);
        let turn = &plan.pitch[count - 3];
        let boundary = &plan.pitch[count - 2];
        assert!(boundary.hz <= turn.hz, "{word} rises at the comma");
        let reset = 12.0 * (plan.pitch[count].hz / boundary.hz).log2();
        assert!(
            (0.0..=1.2).contains(&reset),
            "{word}: reset of {reset} semitones"
        );
    }
}

#[test]
fn connected_speech_anticipates_r_and_n_inside_the_vowel() {
    let voice = Voice {
        gain: 0.35,
        ..Voice::robot()
    };
    let rate = 48_000;
    let relative_shape_error = |classic: &[f32], connected: &[f32]| {
        let energy: f32 = classic.iter().map(|sample| sample * sample).sum();
        let gain = classic
            .iter()
            .zip(connected)
            .map(|(a, b)| a * b)
            .sum::<f32>()
            / energy;
        let error: f32 = classic
            .iter()
            .zip(connected)
            .map(|(a, b)| (b - gain * a).powi(2))
            .sum();
        error / (gain * gain * energy)
    };
    for symbol in ["R", "N"] {
        let mut plan = Plan {
            phones: vec![
                Phone {
                    symbol: "AA".into(),
                    start: 0.0,
                    end: 0.18,
                },
                Phone {
                    symbol: symbol.into(),
                    start: 0.18,
                    end: 0.27,
                },
            ],
            duration: 0.27,
            ..Plan::default()
        };
        let classic = render(&plan, voice, rate).unwrap();
        let connected =
            render_with_articulation(&plan, voice, rate, SpeechArticulation::Connected).unwrap();
        let steady = 2400..4800;
        let vowel_tail = 7320..8520;
        assert!(
            relative_shape_error(&classic.samples[steady.clone()], &connected.samples[steady])
                < 1e-8
        );
        assert!(
            relative_shape_error(
                &classic.samples[vowel_tail.clone()],
                &connected.samples[vowel_tail]
            ) > 0.005,
            "{symbol}"
        );

        plan.phones[1].start += 0.1;
        plan.phones[1].end += 0.1;
        plan.duration += 0.1;
        let separated =
            render_with_articulation(&plan, voice, rate, SpeechArticulation::Connected).unwrap();
        assert_eq!(
            separated.samples,
            render(&plan, voice, rate).unwrap().samples
        );
    }
}

#[test]
fn connected_velar_release_is_brighter_before_a_front_vowel() {
    let rate = 48_000;
    let mut plan = Plan {
        phones: vec![
            Phone {
                symbol: "K".into(),
                start: 0.0,
                end: 0.08,
            },
            Phone {
                symbol: "IY".into(),
                start: 0.08,
                end: 0.2,
            },
        ],
        duration: 0.2,
        ..Plan::default()
    };
    let render_burst = |plan: &Plan| {
        let audio =
            render_with_articulation(plan, Voice::robot(), rate, SpeechArticulation::Connected)
                .unwrap();
        assert!(audio.samples[..3264].iter().all(|sample| *sample == 0.0));
        let burst = &audio.samples[3264..3840];
        let movement: f32 = burst
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).powi(2))
            .sum();
        let energy: f32 = burst.iter().map(|sample| sample * sample).sum();
        movement / energy
    };
    let front = render_burst(&plan);
    plan.phones[1].symbol = "UW".into();
    assert!(front > 1.2 * render_burst(&plan));
}

#[test]
fn w_opens_toward_the_adjacent_vowel_during_its_own_phone() {
    let rate = 48_000;
    let mut plan = Plan {
        phones: vec![
            Phone {
                symbol: "W".into(),
                start: 0.0,
                end: 0.055,
            },
            Phone {
                symbol: "AE".into(),
                start: 0.055,
                end: 0.20,
            },
        ],
        duration: 0.20,
        ..Plan::default()
    };
    let voice = Voice {
        gain: 0.35,
        ..Voice::robot()
    };
    let brightness = |samples: &[f32]| {
        let movement: f32 = samples
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).powi(2))
            .sum();
        let energy: f32 = samples.iter().map(|sample| sample * sample).sum();
        movement / energy
    };
    let front = render(&plan, voice, rate).unwrap();
    plan.phones[1].symbol = "UW".into();
    let back = render(&plan, voice, rate).unwrap();
    // Both windows are inside W, before either following vowel starts.
    let early = (brightness(&front.samples[240..624]) - brightness(&back.samples[240..624])).abs();
    let front_late = brightness(&front.samples[1728..2592]);
    let back_late = brightness(&back.samples[1728..2592]);
    assert!(
        front_late > 1.2 * back_late && front_late - back_late > 4.0 * early,
        "early difference {early}, late front {front_late}, late back {back_late}"
    );
}

#[test]
fn b_has_a_closed_oral_interval_and_can_carry_quiet_prevoicing() {
    let rate = 48_000;
    let voice = Voice {
        gain: 0.35,
        ..Voice::robot()
    };
    let mut plan = Plan {
        phones: vec![
            Phone {
                symbol: "B".into(),
                start: 0.100,
                end: 0.157,
            },
            Phone {
                symbol: "AE".into(),
                start: 0.157,
                end: 0.282,
            },
        ],
        duration: 0.282,
        ..Plan::default()
    };
    let initial = render(&plan, voice, rate).unwrap();
    let closure = 5760..7008; // 120–146 ms, within B.
    assert!(
        initial.samples[closure.clone()]
            .iter()
            .all(|sample| *sample == 0.0)
    );
    assert!(
        initial.samples[7200..7536]
            .iter()
            .any(|sample| sample.abs() > 0.002)
    );

    plan.phones.insert(
        0,
        Phone {
            symbol: "AA".into(),
            start: 0.0,
            end: 0.100,
        },
    );
    let intervocalic = render(&plan, voice, rate).unwrap();
    let rms = |samples: &[f32]| {
        (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
    };
    let closure = &intervocalic.samples[closure];
    assert!(rms(closure) > 0.0 && rms(closure) < 0.18 * rms(&intervocalic.samples[1920..3840]));
    let crossings = closure
        .windows(2)
        .filter(|pair| pair[0].signum() != pair[1].signum())
        .count();
    assert!((6..=8).contains(&crossings), "{crossings}");
}

#[test]
fn voiced_stop_closure_does_not_cut_the_preceding_waveform() {
    let rate = 48_000;
    let plan = Plan {
        phones: vec![
            Phone {
                symbol: "AA".into(),
                start: 0.0,
                end: 0.10,
            },
            Phone {
                symbol: "B".into(),
                start: 0.10,
                end: 0.17,
            },
        ],
        duration: 0.17,
        ..Plan::default()
    };
    for speech_hz in [117.0, 135.0, 161.0] {
        let voice = Voice {
            speech_hz,
            ..Voice::robot()
        };
        let audio = render(&plan, voice, rate).unwrap();
        let closure = 4800;
        let vowel_peak = audio.samples[3840..4320]
            .iter()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        let jump = (audio.samples[closure] - audio.samples[closure - 1]).abs();
        assert!(jump < 0.001 * vowel_peak, "pitch {speech_hz}, jump {jump}");
    }
}

#[test]
fn contextual_timing_retimes_the_same_phones_cues_and_pitch_targets() {
    let mut pronunciations = Pronunciations::default();
    pronunciations.insert("jtalk", "JH EY1 T AO1 K").unwrap();
    pronunciations.insert("lark", "L AA1 R K").unwrap();
    let voice = Voice::default();
    let text = "Go, can you hear jTalk? Did you find the lark?";
    for (speed, prosody) in [(0.25, SpeechProsody::Legacy), (4.0, SpeechProsody::Preview)] {
        let legacy =
            plan_speech_with_prosody(text, voice, speed, &pronunciations, prosody).unwrap();
        let options = SpeechPlanOptions {
            speed,
            prosody,
            timing: SpeechTiming::Contextual,
        };
        let fitted = plan_speech_with_options(text, voice, &pronunciations, options).unwrap();
        assert_ne!(legacy.duration, fitted.duration);
        assert_eq!(legacy.phones.len(), fitted.phones.len());
        assert_eq!(legacy.pitch.len(), fitted.pitch.len());
        assert_eq!(legacy.cues.len(), fitted.cues.len());
        for (original, current) in legacy.phones.iter().zip(&fitted.phones) {
            assert_eq!(original.symbol, current.symbol);
            assert!(current.end > current.start);
        }
        for (original, current) in legacy.phones.windows(2).zip(fitted.phones.windows(2)) {
            let original_gap = original[1].start - original[0].end;
            let current_gap = current[1].start - current[0].end;
            assert!((original_gap - current_gap).abs() < 1e-10);
        }
        for (before, after) in legacy.pitch.iter().zip(&fitted.pitch) {
            assert_eq!(before.hz, after.hz);
            let index = legacy
                .phones
                .partition_point(|phone| phone.end < before.time);
            let old_phone = &legacy.phones[index];
            let new_phone = &fitted.phones[index];
            let fraction = (before.time - old_phone.start) / (old_phone.end - old_phone.start);
            let expected = new_phone.start + fraction * (new_phone.end - new_phone.start);
            assert!((after.time - expected).abs() < 1e-10);
        }
        for (before, after) in legacy.cues.iter().zip(&fitted.cues) {
            assert_eq!(before.text, after.text);
            assert!(fitted.phones.iter().any(|phone| phone.start == after.start));
            assert!(fitted.phones.iter().any(|phone| phone.end == after.end));
        }
        assert!(
            render(&fitted, voice, 16_000)
                .unwrap()
                .samples
                .iter()
                .all(|sample| sample.is_finite())
        );
    }
}

#[test]
fn contextual_timing_uses_legacy_duration_for_unfitted_phones() {
    let mut pronunciations = Pronunciations::default();
    pronunciations.insert("cot", "K LOT1 T").unwrap();
    let voice = Voice::default();
    let speed = 1.7;
    let legacy = plan_speech("Cot.", voice, speed, &pronunciations).unwrap();
    let options = SpeechPlanOptions {
        speed,
        timing: SpeechTiming::Contextual,
        ..SpeechPlanOptions::default()
    };
    let fitted = plan_speech_with_options("Cot.", voice, &pronunciations, options).unwrap();
    let vowel = &fitted.phones[1];
    let legacy_duration = legacy.phones[1].end - legacy.phones[1].start;
    assert_eq!(vowel.symbol, "LOT");
    assert!((vowel.end - vowel.start - legacy_duration).abs() < 1e-12);
    assert_ne!(legacy.phones[0].end, fitted.phones[0].end);
}

#[test]
fn each_reference_phone_can_be_rendered() {
    assert_eq!(PHONE_SYMBOLS.len(), 44);
    for &symbol in PHONE_SYMBOLS.iter().chain(PHONE_VARIANTS) {
        let plan = Plan {
            phones: vec![Phone {
                symbol: symbol.to_owned(),
                start: 0.0,
                end: 0.12,
            }],
            duration: 0.12,
            ..Plan::default()
        };
        let audio = render(&plan, Voice::default(), 16_000).unwrap();
        assert!(audio.samples.iter().all(|sample| sample.is_finite()));
        assert!(
            audio.samples.iter().any(|sample| sample.abs() > 0.01),
            "{symbol}"
        );
    }
}

#[test]
fn quiet_dialogue_keeps_the_s_and_t_release_in_stay() {
    let plan = Plan {
        phones: [("S", 0.0, 0.075), ("T", 0.075, 0.135), ("EY", 0.135, 0.36)]
            .into_iter()
            .map(|(symbol, start, end)| Phone {
                symbol: symbol.to_owned(),
                start,
                end,
            })
            .collect(),
        duration: 0.36,
        ..Plan::default()
    };
    for rate in [16_000, 48_000] {
        let audio = render(&plan, Voice::robot(), rate).unwrap();
        let rms = |start: f64, end: f64| {
            let first = (start * f64::from(rate)).round() as usize;
            let last = (end * f64::from(rate)).round() as usize;
            let samples = &audio.samples[first..last];
            (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32)
                .sqrt()
        };
        let vowel = rms(0.165, 0.225);
        let s_middle = rms(0.028, 0.047);
        let t_release = rms(0.123, 0.135);
        // Dialogue turbulence sits at -12 dB with its top end rounded off.
        assert!(
            (0.015..0.06).contains(&(s_middle / vowel)),
            "{rate} Hz: S center {s_middle}, vowel {vowel}"
        );
        assert!(rms(0.054, 0.070) < 0.65 * s_middle);
        assert_eq!(rms(0.075, 0.123), 0.0, "{rate} Hz: T closure");
        assert!(
            (0.01..0.08).contains(&(t_release / vowel)),
            "{rate} Hz: T {t_release}, vowel {vowel}"
        );
    }
}

#[test]
#[cfg(feature = "musicxml")]
fn sung_with_has_a_voiced_dental_without_strong_high_frequency_ripple() {
    let plan = plan_song(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/stay-with-me.musicxml"
        ),
        &SongOptions::default(),
        &Pronunciations::default(),
    )
    .unwrap();
    let with = &plan.cues[1];
    let dental = plan
        .phones
        .iter()
        .find(|phone| phone.symbol == "DH")
        .unwrap();
    assert_eq!(with.text, "with");
    // The M of "me" is sung slightly ahead of its note, shortening the DH.
    let m = plan
        .phones
        .iter()
        .find(|phone| phone.symbol == "M")
        .unwrap();
    assert!((dental.end - m.start).abs() < 1e-8);
    assert!(with.end - dental.end < 0.06 && dental.end < with.end);
    let audio = render_singing(&plan, Voice::robot(), 48_000).unwrap();
    let start = ((dental.start + 0.005) * 48_000.0).round() as usize;
    let end = ((dental.end - 0.010) * 48_000.0).round() as usize;
    let samples = &audio.samples[start..end];
    let power: f32 = samples.iter().map(|sample| sample.powi(2)).sum();
    let ripple: f32 = samples
        .windows(3)
        .map(|w| (w[0] - 2.0 * w[1] + w[2]).powi(2))
        .sum();
    assert!(power / samples.len() as f32 > 0.002);
    // A second difference strongly weights the high-frequency portion.
    assert!(ripple / power < 0.003);
}

#[test]
fn default_dialogue_breath_is_present_below_voicing() {
    // A held vowel at a pitch with an integer period: without breath it
    // repeats exactly, and breath adds a small aperiodic component.
    let plan = Plan {
        phones: vec![Phone {
            symbol: "AA".to_owned(),
            start: 0.0,
            end: 0.5,
        }],
        duration: 0.5,
        ..Plan::default()
    };
    let aperiodic = |breath: f64, clean: bool| {
        let voice = Voice {
            speech_hz: 125.0,
            jitter_cents: 0.0,
            breath,
            ..Voice::default()
        };
        let audio = if clean {
            render_clean(&plan, voice, 48_000, SpeechArticulation::Classic).unwrap()
        } else {
            render(&plan, voice, 48_000).unwrap()
        };
        // End before the final fade of the last phone (120 ms in dialogue).
        let samples = &audio.samples[4800..16_800];
        let error: f64 = samples
            .iter()
            .zip(&samples[384..])
            .map(|(a, b)| f64::from(a - b).powi(2))
            .sum();
        let power: f64 = samples.iter().map(|s| f64::from(s * s)).sum();
        error / power
    };
    let dry = aperiodic(0.0, false);
    let default = aperiodic(Voice::default().breath, false);
    let desktop = aperiodic(0.73, false);
    let clean = aperiodic(0.73, true);
    assert!(dry < 1e-6, "{dry}");
    assert!(default > 1e-7 && default < 1e-3, "{default}");
    assert!(desktop > default && desktop < 0.003, "{desktop}");
    assert!(
        clean > 1e-7 && clean < desktop,
        "classic {desktop}, clean {clean}"
    );

    let voice = Voice::robot();
    let dry_clean = render_clean(&plan, voice, 48_000, SpeechArticulation::Classic).unwrap();
    assert_eq!(
        dry_clean.samples,
        render(&plan, voice, 48_000).unwrap().samples
    );
}

#[test]
fn expressive_dialogue_selects_contextual_forms_and_preserves_overrides() {
    let mut pronunciations = Pronunciations::default();
    let voice = Voice::default();
    let options = SpeechPlanOptions {
        timing: SpeechTiming::Contextual,
        ..SpeechPlanOptions::default()
    };
    let text = "I will record the answer. The record has to stay.";
    let performance = plan_expressive_speech(text, voice, &pronunciations, options).unwrap();
    let phones = |plan: &Plan, index: usize| {
        let cue = &plan.cues[index];
        plan.phones
            .iter()
            .filter(|phone| phone.start >= cue.start && phone.end <= cue.end)
            .map(|phone| phone.symbol.clone())
            .collect::<Vec<_>>()
    };
    let plan = performance.plan();
    assert_eq!(&phones(plan, 2)[..2], ["R", "AX"]);
    assert_eq!(phones(plan, 3), ["DH", "IY"]);
    assert_eq!(&phones(plan, 6)[..2], ["R", "EH"]);
    assert_ne!(phones(plan, 8), ["T", "UW"]);
    let audio =
        render_performance(&performance, voice, 24_000, SpeechArticulation::Connected).unwrap();
    assert!(audio.samples.iter().all(|sample| sample.is_finite()));

    pronunciations.insert("record", "R IY1 K ER0 D").unwrap();
    let custom = plan_expressive_speech(text, voice, &pronunciations, options).unwrap();
    assert_eq!(phones(custom.plan(), 2), ["R", "IY", "K", "ER", "D"]);
    assert_eq!(phones(custom.plan(), 6), ["R", "IY", "K", "ER", "D"]);
}

#[test]
#[cfg(feature = "musicxml")]
fn expressive_song_fits_consonants_around_the_original_score() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/stay-with-me.musicxml"
    );
    let options = SongOptions::default();
    let pronunciations = Pronunciations::default();
    let classic = plan_song(path, &options, &pronunciations).unwrap();
    let expressive = plan_expressive_song(path, &options, &pronunciations).unwrap();
    assert_eq!(expressive.plan().cues, classic.cues);
    assert_eq!(expressive.plan().pitch, classic.pitch);
    let vowel = expressive
        .plan()
        .phones
        .iter()
        .find(|phone| phone.symbol == "EY")
        .unwrap();
    assert!((vowel.start - expressive.plan().cues[0].start).abs() < 1e-9);
    let voice = Voice {
        vibrato_cents: 28.0,
        ..Voice::default()
    };
    let audio =
        render_performance(&expressive, voice, 16_000, SpeechArticulation::Connected).unwrap();
    assert_eq!(audio.samples.len(), 76_800);
    assert!(audio.samples.iter().all(|sample| sample.is_finite()));
}

fn band_power(samples: &[f32], frequencies: std::ops::Range<usize>, rate: u32) -> f64 {
    frequencies
        .step_by(100)
        .map(|hz| {
            let angle = std::f64::consts::TAU * hz as f64 / f64::from(rate);
            let coefficient = 2.0 * angle.cos();
            let mut previous = 0.0;
            let mut older = 0.0;
            for (i, &sample) in samples.iter().enumerate() {
                let t = i as f64 / (samples.len() - 1) as f64;
                let window = 0.5 - 0.5 * (std::f64::consts::TAU * t).cos();
                let next = f64::from(sample) * window + coefficient * previous - older;
                older = previous;
                previous = next;
            }
            previous * previous + older * older - coefficient * previous * older
        })
        .sum::<f64>()
}

#[test]
fn shout_blend_keeps_upper_midrange_in_balance() {
    let voice = Voice {
        breath: 0.73,
        ..Voice::default()
    };
    let performance = plan_expressive_speech(
        "Wait! Come back here!",
        voice,
        &Pronunciations::default(),
        SpeechPlanOptions {
            speed: 1.0,
            prosody: SpeechProsody::Preview,
            timing: SpeechTiming::Contextual,
        },
    )
    .unwrap();
    let rate = 48_000;
    let render_delivery = |delivery, articulation| {
        render_with_delivery(
            RenderInput::Performance(&performance),
            voice,
            rate,
            RenderOptions {
                articulation,
                oversample: true,
                ..RenderOptions::default()
            },
            delivery,
        )
        .unwrap()
    };
    let normal = render_delivery(SpeechDelivery::Normal, SpeechArticulation::Connected);
    let shout = render_delivery(SpeechDelivery::Shout, SpeechArticulation::Connected);
    let presence = |samples: &[f32]| {
        let (upper, lower) = samples.chunks_exact((rate / 100) as usize).fold(
            (0.0, 0.0),
            |(upper, lower), frame| {
                (
                    upper + band_power(frame, 2000..4000, rate),
                    lower + band_power(frame, 100..1000, rate),
                )
            },
        );
        upper / lower
    };
    let relative_presence = presence(&shout.samples) / presence(&normal.samples);
    assert!(
        (0.5..2.0).contains(&relative_presence),
        "shout-to-normal relative upper midrange {relative_presence}"
    );
    let pause = |audio: &jtalk::Audio| audio.cues[1].start - audio.cues[0].end;
    assert!((pause(&normal) - pause(&shout)).abs() < 1e-9);
    assert!(shout.cues[0].end + 0.03 < normal.cues[0].end);
    assert!(shout.samples.len() < normal.samples.len());

    let classic = render_delivery(SpeechDelivery::Shout, SpeechArticulation::Classic);
    let extra_seconds =
        (shout.samples.len() as f64 - classic.samples.len() as f64) / f64::from(rate);
    assert!((0.06..=0.086).contains(&extra_seconds));
    assert!((pause(&classic) - pause(&shout)).abs() < 1e-9);
    let quiet_frames = |audio: &jtalk::Audio| {
        let width = (rate / 200) as usize;
        let power = |frame: &[f32]| frame.iter().map(|x| x * x).sum::<f32>();
        let peak = audio
            .samples
            .chunks_exact(width)
            .map(power)
            .fold(0.0_f32, f32::max);
        let start = (audio.cues[1].start * f64::from(rate)).round() as usize;
        let end = (audio.cues[3].end * f64::from(rate)).round() as usize;
        audio.samples[start..end]
            .chunks_exact(width)
            .filter(|frame| power(frame) < peak * 10.0_f32.powf(-3.5))
            .count()
    };
    assert!(quiet_frames(&shout) + 10 < quiet_frames(&classic));
}

#[test]
fn connected_shout_uses_the_preceding_vowel_for_a_final_k() {
    let rate = 48_000;
    let render_coda = |vowel: &str| {
        let plan = Plan {
            phones: vec![
                Phone {
                    symbol: vowel.into(),
                    start: 0.0,
                    end: 0.16,
                },
                Phone {
                    symbol: "K".into(),
                    start: 0.16,
                    end: 0.212,
                },
            ],
            duration: 0.212,
            ..Plan::default()
        };
        render_with_delivery(
            RenderInput::Speech(&plan),
            Voice::robot(),
            rate,
            RenderOptions {
                articulation: SpeechArticulation::Connected,
                ..RenderOptions::default()
            },
            SpeechDelivery::Shout,
        )
        .unwrap()
    };
    let front = render_coda("AE");
    let back = render_coda("UW");
    assert_eq!(front.samples.len(), back.samples.len());
    let brightness = |samples: &[f32]| {
        let burst = &samples[9600..10_170];
        band_power(burst, 2300..3200, rate) / band_power(burst, 1300..2000, rate)
    };
    assert!(brightness(&front.samples) > 2.0 * brightness(&back.samples));
}

#[test]
fn sibilant_preserves_its_band_without_a_strong_high_frequency_tail() {
    let rate = 48_000;
    let voice = Voice {
        breath: 0.35,
        ..Voice::default()
    };
    let plan = plan_speech("Stay", voice, 1.0, &Pronunciations::default()).unwrap();
    let audio = render(&plan, voice, rate).unwrap();
    let samples = &audio.samples[576..2880];
    let articulation = band_power(samples, 3500..6000, rate);
    let fizz = band_power(samples, 8000..20_000, rate);
    assert!(articulation > 1.0);
    assert!(fizz / articulation < 0.01);

    let clean = render_clean(&plan, voice, rate, SpeechArticulation::Classic).unwrap();
    let clean_samples = &clean.samples[576..2880];
    let clean_articulation = band_power(clean_samples, 3500..6000, rate);
    let clean_fizz = band_power(clean_samples, 8000..20_000, rate);
    assert!(clean_articulation > 0.65 * articulation);
    assert!(clean_fizz / clean_articulation < 0.8 * fizz / articulation);
}

#[test]
fn dialogue_keeps_f_audible_below_the_vowel() {
    let rate = 48_000;
    let plan = Plan {
        phones: vec![
            Phone {
                symbol: "F".into(),
                start: 0.0,
                end: 0.10,
            },
            Phone {
                symbol: "AA".into(),
                start: 0.10,
                end: 0.28,
            },
        ],
        duration: 0.28,
        ..Plan::default()
    };
    let voice = Voice::robot();
    let classic = render(&plan, voice, rate).unwrap();
    let clean = render_clean(&plan, voice, rate, SpeechArticulation::Classic).unwrap();
    let level = |samples: &[f32]| {
        let sum = |window: &[f32]| window.iter().map(|x| x * x).sum::<f32>();
        sum(&samples[1200..3600]) / sum(&samples[7200..9600])
    };
    for audio in [classic, clean] {
        let ratio = level(&audio.samples);
        assert!((1e-5..0.012).contains(&ratio), "F-to-vowel power {ratio}");
    }
}

#[test]
fn unknown_words_are_pronounced_and_overrides_take_precedence() {
    let mut pronunciations = Pronunciations::default();
    assert_eq!(
        pronounce("Vexmora", &pronunciations).unwrap(),
        ["V", "EH", "K", "S", "M", "AO", "R", "AX"]
    );
    assert_eq!(
        pronounce("RGB", &pronunciations).unwrap(),
        ["AA", "R", "JH", "IY", "B", "IY"]
    );
    assert_eq!(
        pronounce("B7", &pronunciations).unwrap(),
        ["B", "IY", "S", "EH", "V", "AX", "N"]
    );
    let plan = plan_speech(
        "Welcome, Vexmora. Your code is B7.",
        Voice::default(),
        1.0,
        &pronunciations,
    )
    .unwrap();
    assert_eq!(plan.cues[1].text, "Vexmora");
    assert_eq!(plan.cues[5].text, "B7");
    let audio = render(&plan, Voice::default(), 16_000).unwrap();
    assert!(audio.samples.iter().any(|sample| sample.abs() > 0.02));

    pronunciations
        .insert("Vexmora", "V EH1 K S M OW2 R AX")
        .unwrap();
    assert_eq!(
        pronounce("vexmora", &pronunciations).unwrap(),
        ["V", "EH", "K", "S", "M", "OW", "R", "AX"]
    );
}

#[test]
fn reference_phrase_renders_at_the_desktop_default_breath() {
    let phrase = include_str!("../examples/reference-phrase.txt").trim();
    let voice = Voice {
        breath: 0.73,
        ..Voice::default()
    };
    let plan = plan_speech(phrase, voice, 1.0, &Pronunciations::default()).unwrap();
    let words: Vec<_> = plan.cues.iter().map(|cue| cue.text.as_str()).collect();
    assert_eq!(words.len(), 27);
    assert_eq!(words.first(), Some(&"The"));
    assert_eq!(words.last(), Some(&"wanted"));
    assert_eq!(words.iter().filter(|&&word| word == "loch").count(), 1);
    for symbol in ["ZH", "SH", "TH", "DH", "NG"] {
        assert!(
            plan.phones.iter().any(|phone| phone.symbol == symbol),
            "{symbol}"
        );
    }
    let audio = render(&plan, voice, 24_000).unwrap();
    assert!(audio.samples.iter().all(|sample| sample.abs() < 1.0));
    assert!(audio.samples.iter().any(|sample| sample.abs() > 0.02));
}

#[test]
fn voiceless_stops_release_into_aspiration() {
    let syllable = |stop: &str| Plan {
        phones: [(stop, 0.0, 0.06), ("IY", 0.06, 0.3)]
            .into_iter()
            .map(|(symbol, start, end)| Phone {
                symbol: symbol.to_owned(),
                start,
                end,
            })
            .collect(),
        duration: 0.3,
        ..Plan::default()
    };
    // Aperiodic share of the signal just after the release, at a pitch with
    // a whole-sample period of 384 samples.
    let aperiodic = |stop: &str| {
        let voice = Voice {
            speech_hz: 125.0,
            ..Voice::robot()
        };
        let audio = render(&syllable(stop), voice, 48_000).unwrap();
        let samples = &audio.samples[3360..4320];
        let later = &audio.samples[3360 + 384..4320 + 384];
        let power: f32 = samples.iter().map(|s| s * s).sum();
        let error: f32 = samples
            .iter()
            .zip(later)
            .map(|(a, b)| (a - b).powi(2))
            .sum();
        error / power
    };
    let (tea, dee) = (aperiodic("T"), aperiodic("D"));
    assert!(tea > 0.25 && dee < 0.1, "T {tea}, D {dee}");
}

#[test]
fn clean_speech_limits_aspiration_across_a_word_boundary() {
    let mut plan = Plan {
        phones: vec![
            Phone {
                symbol: "K".into(),
                start: 0.0,
                end: 0.06,
            },
            Phone {
                symbol: "IY".into(),
                start: 0.06,
                end: 0.30,
            },
        ],
        duration: 0.30,
        ..Plan::default()
    };
    let voice = Voice {
        speech_hz: 125.0,
        ..Voice::robot()
    };
    let inside = render_clean(&plan, voice, 48_000, SpeechArticulation::Classic).unwrap();
    plan.cues = vec![
        Cue {
            text: "first".into(),
            start: 0.0,
            end: 0.06,
        },
        Cue {
            text: "second".into(),
            start: 0.06,
            end: 0.30,
        },
    ];
    let across = render_clean(&plan, voice, 48_000, SpeechArticulation::Classic).unwrap();
    let aperiodic = |samples: &[f32]| {
        let window = &samples[4320..4896];
        let delayed = &samples[4704..5280];
        window
            .iter()
            .zip(delayed)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            / window.iter().map(|x| x * x).sum::<f32>()
    };
    assert!(
        aperiodic(&across.samples) < 0.5 * aperiodic(&inside.samples),
        "within word: {}, across words: {}",
        aperiodic(&inside.samples),
        aperiodic(&across.samples)
    );
}

#[test]
fn a_character_line_needs_no_settings_from_the_caller() {
    let speaker = Character::person(PersonKind::Woman, 3).in_mood(Mood::Angry);
    let words = Pronunciations::parse("# names\r\n\r\nTanaka T AA0 N AA1 K AA0 # chief\n").unwrap();
    assert_eq!(
        pronounce("Tanaka", &words).unwrap(),
        ["T", "AA", "N", "AA", "K", "AA"]
    );
    let text = "Tanaka, put that away!";
    let options = RenderOptions {
        oversample: true,
        ..Default::default()
    };
    let plan = plan_speech(text, speaker.voice, speaker.speed, &words).unwrap();
    let by_hand = render_with_delivery(
        RenderInput::Speech(&plan),
        speaker.voice,
        48_000,
        options,
        SpeechDelivery::Shout,
    )
    .unwrap();
    let say = || {
        speaker
            .say(text, SpeechDelivery::Shout, &words, 48_000)
            .unwrap()
    };
    let line = say();
    assert!(line.samples == by_hand.samples);
    assert_eq!(line.cues, by_hand.cues);
    // The same on another thread, as a game renders it.
    let other = std::thread::scope(|scope| scope.spawn(say).join().unwrap());
    assert!(line.samples == other.samples);

    let hurt = render_noise("hurt", speaker.voice, 0, 48_000, options).unwrap();
    assert!(speaker.noise("hurt", 0, 48_000).unwrap().samples == hurt.samples);
}

#[test]
fn override_errors_name_the_line() {
    let error = Pronunciations::parse("Edo EH1 D OW0\n# fine\nKyoto QQ\n").unwrap_err();
    assert!(error.to_string().starts_with("3: "), "{error}");
    assert!(Pronunciations::parse("Edo").is_err());
}

#[test]
fn warming_up_is_repeatable() {
    jtalk::warm().unwrap();
    jtalk::warm().unwrap();
}
