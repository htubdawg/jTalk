//! Research helper: dump a plan, or render it with timing and pitch from a guide file.
use jtalk::{
    Phone, Pitch, Plan, Pronunciations, RenderInput, RenderOptions, SpeechPlanOptions, SpeechTiming,
    Voice, plan_speech_with_options, render_with_options, write_wav,
};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = &args[1];
    let mode = args.get(2).map(String::as_str).unwrap_or("legacy");
    let timing = if mode == "ctx" { SpeechTiming::Contextual } else { SpeechTiming::Legacy };
    let voice = Voice { breath: 0.73, jitter_cents: 0.0, ..Voice::default() };
    let mut plan = plan_speech_with_options(text, voice, &Pronunciations::default(), SpeechPlanOptions { timing, ..SpeechPlanOptions::default() }).unwrap();
    match args.get(3).map(String::as_str) {
        Some("pitch") => { for p in &plan.pitch { println!("{:.3} {:.1}", p.time, p.hz); } return; }
        Some("words") => { for c in &plan.cues { println!("{:.3} {:.3} {}", c.start, c.end, c.text); } return; }
        Some("render") => {
            // args[4]: guide file ("" for none), args[5]: output wav
            let guide = &args[4];
            if !guide.is_empty() { plan = guided(plan, &std::fs::read_to_string(guide).unwrap()); }
            let audio = render_with_options(RenderInput::Speech(&plan), voice, 48_000, RenderOptions { oversample: true, ..RenderOptions::default() }).unwrap();
            let mut f = std::fs::File::create(&args[5]).unwrap();
            write_wav(&audio, &mut f).unwrap();
            return;
        }
        _ => {}
    }
    for p in plan.phones { println!("{:.3} {:.3} {}", p.start, p.end, p.symbol); }
}

/// Guide lines: "W start end" per word in order, "P time hz" pitch points, "D duration".
fn guided(plan: Plan, guide: &str) -> Plan {
    let mut words = Vec::new(); let mut pitch = Vec::new(); let mut duration = plan.duration;
    for line in guide.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        match f[0] {
            "W" => words.push((f[1].parse::<f64>().unwrap(), f[2].parse::<f64>().unwrap())),
            "P" => pitch.push(Pitch { time: f[1].parse().unwrap(), hz: f[2].parse().unwrap() }),
            "D" => duration = f[1].parse().unwrap(),
            _ => {}
        }
    }
    assert_eq!(words.len(), plan.cues.len(), "word count");
    let mut phones = Vec::new(); let mut cues = Vec::new();
    for (cue, &(start, end)) in plan.cues.iter().zip(&words) {
        let map = |t: f64| start + (t - cue.start) / (cue.end - cue.start) * (end - start);
        for p in plan.phones.iter().filter(|p| p.start >= cue.start - 1e-9 && p.end <= cue.end + 1e-9) {
            phones.push(Phone { symbol: p.symbol.clone(), start: map(p.start), end: map(p.end) });
        }
        let mut c = cue.clone(); c.start = start; c.end = end; cues.push(c);
    }
    assert_eq!(phones.len(), plan.phones.len(), "phones outside words");
    Plan { phones, pitch: if pitch.is_empty() { plan.pitch } else { pitch }, cues, duration }
}
