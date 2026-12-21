mod web;

use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand, ValueEnum};
use jtalk::{
    Pronunciations, RenderInput, RenderOptions, Result, SongOptions, SpeechArticulation,
    SpeechDelivery, SpeechPlanOptions, SpeechProsody, SpeechTiming, Voice, plan_expressive_song,
    plan_expressive_speech, plan_song, plan_speech_with_options, render_with_delivery,
    render_with_options, wildlife, write_wav,
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    output: Output,
}

#[derive(Subcommand)]
enum Command {
    /// Serve a local browser interface for text to speech.
    Serve {
        #[arg(long, default_value = "127.0.0.1:8787")]
        bind: SocketAddr,
    },
    /// Speak English text.
    Speak {
        text: String,
        #[arg(long, default_value_t = 1.0)]
        speed: f64,
        /// Dialogue intonation planner.
        #[arg(long, value_enum)]
        prosody: Option<ProsodyMode>,
        /// Dialogue phone duration model.
        #[arg(long, value_enum)]
        timing: Option<TimingMode>,
        /// Acoustic treatment of neighbouring phones.
        #[arg(long, value_enum)]
        articulation: Option<ArticulationMode>,
        /// Voice delivery for dialogue.
        #[arg(long, value_enum, default_value = "normal")]
        delivery: DeliveryMode,
        /// Contextual pronunciation, coordinated stress and a cleaner source.
        #[arg(long)]
        expressive: bool,
        /// Quieter breath and smoother voicing with the selected dialogue plan.
        #[arg(long)]
        clean: bool,
        /// Render internally at twice the WAV sample rate.
        #[arg(long)]
        oversample: bool,
    },
    /// Sing embedded lyrics from a MusicXML or MXL score.
    Sing {
        score: PathBuf,
        #[arg(long)]
        part: Option<String>,
        #[arg(long)]
        verse: Option<String>,
        #[arg(long)]
        voice: Option<String>,
        #[arg(long)]
        staff: Option<String>,
        #[arg(long)]
        bpm: Option<f64>,
        /// Fitted phone timing, score dynamics and note-aware vibrato.
        #[arg(long)]
        expressive: bool,
        /// Render internally at twice the WAV sample rate.
        #[arg(long)]
        oversample: bool,
    },
    /// Render an animal call for jSword (`jtalk call --list` shows them all).
    Call {
        /// jSword animal kind, e.g. shiba_inu.
        kind: Option<String>,
        /// Sound, e.g. bark.
        sound: Option<String>,
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Body size, 0 (small) to 1 (large).
        #[arg(long)]
        size: Option<f64>,
        /// Calm (0) to frantic (1).
        #[arg(long)]
        arousal: Option<f64>,
        /// List every sound.
        #[arg(long)]
        list: bool,
        /// Render every sound into the --output directory with a manifest.
        #[arg(long)]
        export_all: bool,
        /// Variants per one-shot when exporting (loops get two).
        #[arg(long, default_value_t = 8)]
        variants: u64,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ProsodyMode {
    Legacy,
    Preview,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum TimingMode {
    Legacy,
    Contextual,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum ArticulationMode {
    Classic,
    Connected,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum DeliveryMode {
    Normal,
    Whisper,
    Shout,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Preset {
    Default,
    Robot,
}

#[derive(Args)]
struct Output {
    /// WAV output path, or "-" for standard output.
    #[arg(short, long, global = true, default_value = "-")]
    output: PathBuf,
    #[arg(long, global = true, default_value_t = 48_000)]
    sample_rate: u32,
    #[arg(long, global = true, value_enum)]
    preset: Option<Preset>,
    /// Speaking pitch in Hz. Singing takes pitch from the score.
    #[arg(long, global = true)]
    pitch: Option<f64>,
    #[arg(long, global = true)]
    formant_scale: Option<f64>,
    #[arg(long, global = true)]
    breath: Option<f64>,
    /// Period-to-period pitch variation, in cents. Also scales shimmer and slow pitch wander.
    #[arg(long, global = true)]
    jitter: Option<f64>,
    /// Vibrato depth in cents.
    #[arg(long, global = true)]
    vibrato: Option<f64>,
    #[arg(long, global = true)]
    vibrato_hz: Option<f64>,
    /// Output gain; classic renders peak-normalize near -1 dBFS at 0.8
    #[arg(long, global = true)]
    gain: Option<f64>,
    /// Text file with one "word PHONE PHONE ..." override per line.
    #[arg(long, global = true)]
    pronunciations: Option<PathBuf>,
}

fn load_overrides(path: Option<&Path>) -> Result<Pronunciations> {
    let mut pronunciations = Pronunciations::default();
    if let Some(path) = path {
        let reader = BufReader::new(File::open(path)?);
        for (index, line) in reader.lines().enumerate() {
            let line = line?;
            let rule = line.split('#').next().unwrap().trim();
            if rule.is_empty() {
                continue;
            }
            let (word, phones) = rule.split_once(char::is_whitespace).unwrap_or((rule, ""));
            pronunciations.insert(word, phones).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}:{}: {error}", path.display(), index + 1),
                )
            })?;
        }
    }
    Ok(pronunciations)
}

fn run(cli: Cli) -> Result<()> {
    let settings = cli.output;
    let preset = match settings.preset.unwrap_or(Preset::Default) {
        Preset::Default => Voice::default(),
        Preset::Robot => Voice::robot(),
    };
    let voice = Voice {
        speech_hz: settings.pitch.unwrap_or(preset.speech_hz),
        formant_scale: settings.formant_scale.unwrap_or(preset.formant_scale),
        breath: settings.breath.unwrap_or(preset.breath),
        jitter_cents: settings.jitter.unwrap_or(preset.jitter_cents),
        vibrato_cents: settings.vibrato.unwrap_or(preset.vibrato_cents),
        vibrato_hz: settings.vibrato_hz.unwrap_or(preset.vibrato_hz),
        gain: settings.gain.unwrap_or(preset.gain),
    };
    let pronunciations = load_overrides(settings.pronunciations.as_deref())?;
    let audio = match cli.command {
        Command::Call {
            kind,
            sound,
            seed,
            size,
            arousal,
            list,
            export_all,
            variants,
        } => {
            if list {
                for entry in wildlife::SOUNDS {
                    let looped = if entry.looped { " (loop)" } else { "" };
                    println!(
                        "{} {}  [{}]{looped}  {}",
                        entry.kind, entry.sound, entry.clip, entry.basis
                    );
                }
                return Ok(());
            }
            let options = wildlife::CallOptions {
                seed,
                size,
                arousal,
            };
            if export_all {
                return export_wildlife(&settings.output, variants, settings.sample_rate);
            }
            let (Some(kind), Some(sound)) = (kind, sound) else {
                return Err("give a kind and a sound, or --list".into());
            };
            wildlife::render_call(&kind, &sound, options, settings.sample_rate)?.audio
        }
        Command::Serve { bind } => return web::serve(bind, &pronunciations),
        Command::Speak {
            text,
            speed,
            prosody,
            timing,
            articulation,
            delivery,
            expressive,
            clean,
            oversample,
        } => {
            let prosody = match prosody.unwrap_or(if expressive {
                ProsodyMode::Preview
            } else {
                ProsodyMode::Legacy
            }) {
                ProsodyMode::Legacy => SpeechProsody::Legacy,
                ProsodyMode::Preview => SpeechProsody::Preview,
            };
            let timing = match timing.unwrap_or(if expressive {
                TimingMode::Contextual
            } else {
                TimingMode::Legacy
            }) {
                TimingMode::Legacy => SpeechTiming::Legacy,
                TimingMode::Contextual => SpeechTiming::Contextual,
            };
            let articulation = match articulation.unwrap_or(if expressive {
                ArticulationMode::Connected
            } else {
                ArticulationMode::Classic
            }) {
                ArticulationMode::Classic => SpeechArticulation::Classic,
                ArticulationMode::Connected => SpeechArticulation::Connected,
            };
            let options = SpeechPlanOptions {
                speed,
                prosody,
                timing,
            };
            let render_options = RenderOptions {
                articulation,
                clean,
                oversample,
            };
            let delivery = match delivery {
                DeliveryMode::Normal => SpeechDelivery::Normal,
                DeliveryMode::Whisper => SpeechDelivery::Whisper,
                DeliveryMode::Shout => SpeechDelivery::Shout,
            };
            if expressive {
                let performance = plan_expressive_speech(&text, voice, &pronunciations, options)?;
                render_with_delivery(
                    RenderInput::Performance(&performance),
                    voice,
                    settings.sample_rate,
                    render_options,
                    delivery,
                )?
            } else {
                let plan = plan_speech_with_options(&text, voice, &pronunciations, options)?;
                render_with_delivery(
                    RenderInput::Speech(&plan),
                    voice,
                    settings.sample_rate,
                    render_options,
                    delivery,
                )?
            }
        }
        Command::Sing {
            score,
            part,
            verse,
            voice: score_voice,
            staff,
            bpm,
            expressive,
            oversample,
        } => {
            let options = SongOptions {
                part,
                verse,
                voice: score_voice,
                staff,
                default_bpm: bpm,
            };
            if expressive {
                let voice = if settings.vibrato.is_none()
                    && !matches!(settings.preset, Some(Preset::Robot))
                {
                    Voice {
                        vibrato_cents: 28.0,
                        ..voice
                    }
                } else {
                    voice
                };
                let performance = plan_expressive_song(score, &options, &pronunciations)?;
                render_with_options(
                    RenderInput::Performance(&performance),
                    voice,
                    settings.sample_rate,
                    RenderOptions {
                        articulation: SpeechArticulation::Connected,
                        oversample,
                        ..RenderOptions::default()
                    },
                )?
            } else {
                let plan = plan_song(score, &options, &pronunciations)?;
                render_with_options(
                    RenderInput::Singing(&plan),
                    voice,
                    settings.sample_rate,
                    RenderOptions {
                        oversample,
                        ..RenderOptions::default()
                    },
                )?
            }
        }
    };
    if settings.output == Path::new("-") {
        write_wav(&audio, BufWriter::new(io::stdout().lock()))
    } else {
        write_wav(&audio, BufWriter::new(File::create(settings.output)?))
    }
}

/// Write every wildlife sound as `kind/clip_sound_NN.wav` under `directory`,
/// plus `manifest.json` with each file's timing.
fn export_wildlife(directory: &Path, variants: u64, sample_rate: u32) -> Result<()> {
    if directory == Path::new("-") {
        return Err("--export-all needs an output directory (-o DIR)".into());
    }
    let mut entries = Vec::new();
    for entry in wildlife::SOUNDS {
        let count = if entry.looped { 2 } else { variants.max(1) };
        std::fs::create_dir_all(directory.join(entry.kind))?;
        for variant in 1..=count {
            let options = wildlife::CallOptions {
                seed: variant,
                ..Default::default()
            };
            let call = wildlife::render_call(entry.kind, entry.sound, options, sample_rate)?;
            let name = format!(
                "{}/{}_{}_{variant:02}.wav",
                entry.kind, entry.clip, entry.sound
            );
            write_wav(
                &call.audio,
                BufWriter::new(File::create(directory.join(&name))?),
            )?;
            let duration = call.audio.samples.len() as f64 / f64::from(sample_rate);
            entries.push(serde_json::json!({
                "file": name,
                "kind": entry.kind,
                "jsword_kind": wildlife::jsword_kind(entry.kind),
                "clip": entry.clip,
                "sound": entry.sound,
                "variant": variant,
                "loop": call.looped,
                "duration": (duration * 1000.0).round() / 1000.0,
                "onset": (call.onset * 1000.0).round() / 1000.0,
                "peak": (call.peak * 1000.0).round() / 1000.0,
                "basis": entry.basis,
            }));
        }
        eprintln!("{} {}: {count}", entry.kind, entry.sound);
    }
    let manifest = serde_json::json!({ "sample_rate": sample_rate, "files": entries });
    std::fs::write(
        directory.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;
    Ok(())
}

fn main() -> std::process::ExitCode {
    if let Err(error) = run(Cli::parse()) {
        eprintln!("jtalk: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
