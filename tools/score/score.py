#!/usr/bin/env python3
"""Score jTalk renders automatically and compare two builds.

Renders every case in tools/score/cases.toml with each build, then measures:

* intelligibility: Whisper transcript, word error rate against the expected
  words, and the recognizer's mean word probability;
* quality: DNSMOS P.835 signal (SIG), background (BAK) and overall (OVRL);
* acoustics: duration, pitch median/range, voiced fraction, high-band energy,
  peak level and the quiet gaps inside the phrase.

Usage (from the repository root, with tools/score/requirements.txt installed):

    python tools/score/score.py compare --baseline gpt-branch-one
    python tools/score/score.py compare --baseline HEAD~3 --candidate HEAD
    python tools/score/score.py compare --baseline HEAD --group pairs

The candidate defaults to the working tree, uncommitted edits included.
Results are cached per build in target/score/, so re-running a comparison
only scores builds that changed. The report is written to
target/score/report/ as report.md plus listen/, a blind A/B page that
holds only the cases whose audio changed (or those named with --listen).
"""

from __future__ import annotations

import argparse
import hashlib
import html
import json
import os
import random
import re
import shlex
import shutil
import subprocess
import sys
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
CASES = Path(__file__).with_name("cases.toml")
WORK = ROOT / "target" / "score"
RENDER_RATE = 48_000
METRIC_RATE = 16_000
LISTEN_LUFS = -23.0
QUIET_DB = 35.0  # a 5 ms window this far below the loudest one counts as quiet
QUIET_MIN = 0.040  # report quiet stretches at least this long (seconds)
METRICS_VERSION = 2  # bump when a metric changes so cached results are rescored

# A change past one of these marks a case as a regression or an improvement.
THRESHOLDS = {
    "wer": 0.0,  # any change in recognized words
    "word_prob": 0.05,
    "dnsmos_ovrl": 0.10,
    "dnsmos_sig": 0.10,
    "p_correct": 0.10,
}


# --------------------------------------------------------------------------
# Builds


def git(*args: str, cwd: Path = ROOT) -> str:
    return subprocess.run(
        ["git", *args], cwd=cwd, check=True, capture_output=True, text=True
    ).stdout.strip()


def build_key(rev: str | None) -> tuple[str, str]:
    """Return (cache key, description) for a revision or the working tree."""
    if rev is not None:
        commit = git("rev-parse", "--verify", f"{rev}^{{commit}}")
        return commit[:12], f"{rev} ({commit[:9]})"
    head = git("rev-parse", "HEAD")
    diff = git("diff", "HEAD", "--", "src", "Cargo.toml", "Cargo.lock", "data")
    untracked = git("ls-files", "--others", "--exclude-standard", "--", "src", "data")
    if not diff and not untracked:
        return head[:12], f"working tree ({head[:9]}, clean)"
    digest = hashlib.sha1((diff + untracked).encode()).hexdigest()[:8]
    return f"{head[:12]}-dirty-{digest}", f"working tree ({head[:9]} + edits)"


def build(rev: str | None, key: str) -> Path:
    """Build the jtalk binary for a revision (or the working tree) once."""
    binary = WORK / "bin" / key / "jtalk"
    if binary.exists():
        return binary
    binary.parent.mkdir(parents=True, exist_ok=True)
    # Cargo tracks changes by file time within one source tree. A build from
    # another checkout must not share its output folder, or Cargo can reuse
    # a binary built from different source.
    target = WORK / "cargo" / ("tree" if rev is None else key)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    if rev is None:
        source = ROOT
    else:
        source = WORK / "src" / key
        if not source.exists():
            source.parent.mkdir(parents=True, exist_ok=True)
            git("worktree", "add", "--detach", str(source), rev)
    print(f"building {key} …", file=sys.stderr)
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "--bin", "jtalk", "--quiet"],
        cwd=source,
        env=env,
        check=True,
    )
    shutil.copy2(target / "release" / "jtalk", binary)
    if rev is not None:
        git("worktree", "remove", "--force", str(source))
    return binary


# --------------------------------------------------------------------------
# Cases


def load_cases(groups: list[str] | None, ids: list[str] | None) -> list[dict]:
    cases = tomllib.loads(CASES.read_text())["case"]
    seen = set()
    for case in cases:
        if case["id"] in seen:
            raise SystemExit(f"duplicate case id {case['id']!r}")
        seen.add(case["id"])
        if ("text" in case) == ("score" in case):
            raise SystemExit(f"case {case['id']!r} needs exactly one of text or score")
    if groups:
        cases = [c for c in cases if c.get("group") in groups]
    if ids:
        cases = [c for c in cases if c["id"] in ids]
    if not cases:
        raise SystemExit("no cases selected")
    return cases


def score_lyrics(path: Path) -> str:
    """Words sung in a MusicXML score: verse 1 lyrics joined by syllabic."""
    words, current = [], ""
    for lyric in ET.parse(path).getroot().iter("lyric"):
        if lyric.get("number", "1") != "1":
            continue
        text = lyric.findtext("text")
        if text is None:
            continue
        current += text
        if lyric.findtext("syllabic", "single") in ("single", "end"):
            words.append(current)
            current = ""
    if current:
        words.append(current)
    return " ".join(words)


def expected_words(case: dict) -> str:
    if "expect" in case:
        return case["expect"]
    if "text" in case:
        return case["text"]
    return score_lyrics(ROOT / case["score"])


# Flags added to every plain spoken case, e.g. the desktop app's settings.
SPEAK_FLAGS: list[str] = []
DESKTOP_FLAGS = ["--breath", "0.73", "--jitter", "0", "--oversample"]


def render(binary: Path, case: dict, out: Path) -> None:
    if "text" in case:
        # Cases with their own flags test another mode; leave them as written.
        extra = [] if "flags" in case else SPEAK_FLAGS
        command = [str(binary), "speak", case["text"], *extra]
    else:
        command = [str(binary), "sing", str(ROOT / case["score"])]
    command += [*case.get("flags", []), "--sample-rate", str(RENDER_RATE), "-o", str(out)]
    subprocess.run(command, check=True, capture_output=True)


# --------------------------------------------------------------------------
# Metrics

_whisper = None
_phoneme = None
PHONEME_MODEL = "facebook/wav2vec2-lv-60-espeak-cv-ft"
# Each consonant is identified against the others in its class.
CONSONANT_CLASSES = [
    ["p", "b", "t", "d", "k", "ɡ"],
    ["f", "v", "θ", "ð", "s", "z", "ʃ", "ʒ"],
    ["m", "n", "ŋ"],
    ["l", "ɹ", "w", "j"],
]


def normalize(text: str) -> list[str]:
    text = text.lower().replace("’", "'")
    return re.findall(r"[a-z0-9']+", text)


def word_errors(reference: list[str], hypothesis: list[str]) -> int:
    row = list(range(len(hypothesis) + 1))
    for i, ref in enumerate(reference, 1):
        previous, row[0] = row[0], i
        for j, hyp in enumerate(hypothesis, 1):
            previous, row[j] = row[j], min(
                row[j] + 1, row[j - 1] + 1, previous + (ref != hyp)
            )
    return row[-1]


def transcribe(audio: np.ndarray, model_name: str) -> tuple[str, float]:
    global _whisper
    if _whisper is None:
        from faster_whisper import WhisperModel

        threads = os.cpu_count() or 4
        _whisper = WhisperModel(model_name, device="cpu", compute_type="int8", cpu_threads=threads)
    segments, _ = _whisper.transcribe(
        audio,
        language="en",
        beam_size=5,
        temperature=0.0,
        condition_on_previous_text=False,
        vad_filter=False,
        word_timestamps=True,
    )
    text, probabilities = [], []
    for segment in segments:
        text.append(segment.text)
        probabilities += [w.probability for w in segment.words or []]
    mean = float(np.mean(probabilities)) if probabilities else 0.0
    return " ".join(t.strip() for t in text), mean


def quiet_gaps(audio: np.ndarray, rate: int) -> list[float]:
    """Lengths of quiet stretches between the first and last loud window."""
    window = int(0.005 * rate)
    frames = len(audio) // window
    if frames == 0:
        return []
    rms = np.sqrt(np.mean(audio[: frames * window].reshape(frames, window) ** 2, axis=1))
    level = 20 * np.log10(np.maximum(rms, 1e-10))
    loud = level >= level.max() - QUIET_DB
    indices = np.flatnonzero(loud)
    gaps, run = [], 0
    for is_loud in loud[indices[0] : indices[-1] + 1]:
        if is_loud:
            if run:
                gaps.append(run * 0.005)
            run = 0
        else:
            run += 1
    return [round(g, 3) for g in gaps if g >= QUIET_MIN]


def parse_ipa(ipa: str) -> tuple[list[str], list[int]]:
    """Split "n aʊ {t} aɪ" into phones and the indices of the braced slots."""
    phones, slots = [], []
    for token in ipa.split():
        if token.startswith("{") and token.endswith("}"):
            slots.append(len(phones))
            token = token[1:-1]
        phones.append(token)
    return phones, slots


def identify_consonants(audio: np.ndarray, ipa: str) -> dict:
    """Forced-choice consonant identification with a phoneme recognizer.

    For every braced slot, each consonant of the same class is put in its
    place and the recognizer's CTC likelihood of the whole phone sequence
    is compared. There is no language model, so only the acoustics decide.
    """
    global _phoneme
    import torch
    from transformers import AutoModelForCTC, AutoProcessor

    if _phoneme is None:
        processor = AutoProcessor.from_pretrained(PHONEME_MODEL)
        model = AutoModelForCTC.from_pretrained(PHONEME_MODEL).eval()
        _phoneme = processor, model
    processor, model = _phoneme
    vocab = processor.tokenizer.get_vocab()
    values = processor(audio, sampling_rate=METRIC_RATE, return_tensors="pt").input_values
    with torch.no_grad():
        logits = model(values).logits[0]
    log_probs = torch.log_softmax(logits, dim=-1)
    free = processor.decode(logits.argmax(-1))

    def nll(phones: list[str]) -> float:
        missing = [p for p in phones if p not in vocab]
        if missing:
            raise SystemExit(f"phones not in the recognizer's inventory: {missing}")
        target = torch.tensor([[vocab[p] for p in phones]])
        return float(torch.nn.functional.ctc_loss(
            log_probs.unsqueeze(1), target, torch.tensor([log_probs.shape[0]]),
            torch.tensor([len(phones)]), blank=processor.tokenizer.pad_token_id,
            reduction="sum", zero_infinity=True,
        ))

    phones, slots = parse_ipa(ipa)
    results = []
    for slot in slots:
        expected = phones[slot]
        group = next(g for g in CONSONANT_CLASSES if expected in g)
        scores = []
        for option in group:
            trial = list(phones)
            trial[slot] = option
            scores.append(-nll(trial))
        scores = np.array(scores)
        posterior = np.exp(scores - scores.max())
        posterior /= posterior.sum()
        best = group[int(np.argmax(scores))]
        results.append({"expected": expected, "heard": best,
                        "p_correct": float(posterior[group.index(expected)])})
    return {"phones_heard": free, "consonants": results}


def measure(path: Path, expected: str, asr_model: str, ipa: str | None = None) -> dict:
    import librosa
    import soundfile
    from speechmos import dnsmos

    audio, rate = soundfile.read(path, dtype="float64")
    if audio.ndim > 1:
        audio = audio.mean(axis=1)
    low = librosa.resample(audio, orig_sr=rate, target_sr=METRIC_RATE).astype(np.float32)

    heard, word_prob = transcribe(low, asr_model)
    reference = normalize(expected)
    errors = word_errors(reference, normalize(heard))

    peak = float(np.max(np.abs(low))) or 1.0
    mos = dnsmos.run(np.clip(low / peak * 0.9, -1, 1), sr=METRIC_RATE)

    f0, voiced, _ = librosa.pyin(
        low, fmin=60, fmax=700, sr=METRIC_RATE, frame_length=1024, hop_length=160
    )
    f0 = f0[voiced & np.isfinite(f0)]
    spectrum = np.abs(np.fft.rfft(audio)) ** 2
    freqs = np.fft.rfftfreq(len(audio), 1 / rate)
    total = spectrum[freqs >= 50].sum() or 1e-20

    gaps = quiet_gaps(audio, rate)
    phonetic = identify_consonants(low, ipa) if ipa else {}
    return {
        **phonetic,
        "heard": heard,
        "wer": errors / max(len(reference), 1),
        "word_prob": word_prob,
        "dnsmos_sig": float(mos["sig_mos"]),
        "dnsmos_bak": float(mos["bak_mos"]),
        "dnsmos_ovrl": float(mos["ovrl_mos"]),
        "dnsmos_p808": float(mos["p808_mos"]),
        "duration": len(audio) / rate,
        "f0_median": float(np.median(f0)) if f0.size else 0.0,
        "f0_range_st": float(12 * np.log2(np.percentile(f0, 95) / np.percentile(f0, 5)))
        if f0.size
        else 0.0,
        "voiced_fraction": float(np.mean(voiced)),
        "high_band_db": float(
            10 * np.log10(spectrum[(freqs >= 4000) & (freqs < 8000)].sum() / total + 1e-20)
        ),
        "peak_dbfs": float(20 * np.log10(np.max(np.abs(audio)) + 1e-20)),
        "quiet_gaps": gaps,
        "longest_gap": max(gaps, default=0.0),
    }


def score_build(rev: str | None, cases: list[dict], asr_model: str) -> tuple[str, str, dict]:
    key, label = build_key(rev)
    binary = build(rev, key)
    folder = WORK / "runs" / key
    if SPEAK_FLAGS:
        folder /= "flags-" + hashlib.sha1(" ".join(SPEAK_FLAGS).encode()).hexdigest()[:8]
    folder.mkdir(parents=True, exist_ok=True)
    cache_path = folder / "results.json"
    cache = json.loads(cache_path.read_text()) if cache_path.exists() else {}
    results = {}
    for case in cases:
        wav = folder / f"{case['id']}.wav"
        render(binary, case, wav)
        digest = hashlib.sha1(wav.read_bytes()).hexdigest()
        stamp = f"{digest}:{asr_model}:{METRICS_VERSION}:{expected_words(case)}:{case.get('ipa', '')}"
        cached = cache.get(case["id"])
        if cached and cached.get("stamp") == stamp:
            results[case["id"]] = cached
            continue
        print(f"  scoring {key} {case['id']}", file=sys.stderr)
        entry = measure(wav, expected_words(case), asr_model, case.get("ipa"))
        entry.update(stamp=stamp, audio=digest, wav=str(wav))
        results[case["id"]] = cache[case["id"]] = entry
        cache_path.write_text(json.dumps(cache, indent=1))
    return key, label, results


# --------------------------------------------------------------------------
# Reporting


def verdict(a: dict, b: dict, case: dict | None = None) -> str:
    if a["audio"] == b["audio"]:
        return "same"
    hit = lambda r: case is not None and "target" in case and target_heard(case, r)
    right = lambda r: sum(c["heard"] == c["expected"] for c in r.get("consonants", []))
    p_right = lambda r: sum(c["p_correct"] for c in r.get("consonants", []))
    worse = (
        right(b) < right(a)
        or p_right(b) < p_right(a) - THRESHOLDS["p_correct"]
        or (hit(a) and not hit(b))
        or
        b["wer"] > a["wer"] + THRESHOLDS["wer"]
        or b["word_prob"] < a["word_prob"] - THRESHOLDS["word_prob"]
        or b["dnsmos_ovrl"] < a["dnsmos_ovrl"] - THRESHOLDS["dnsmos_ovrl"]
        or b["dnsmos_sig"] < a["dnsmos_sig"] - THRESHOLDS["dnsmos_sig"]
    )
    better = (
        right(b) > right(a)
        or p_right(b) > p_right(a) + THRESHOLDS["p_correct"]
        or (hit(b) and not hit(a))
        or b["wer"] < a["wer"] - THRESHOLDS["wer"]
        or b["word_prob"] > a["word_prob"] + THRESHOLDS["word_prob"]
        or b["dnsmos_ovrl"] > a["dnsmos_ovrl"] + THRESHOLDS["dnsmos_ovrl"]
        or b["dnsmos_sig"] > a["dnsmos_sig"] + THRESHOLDS["dnsmos_sig"]
    )
    if worse and better:
        return "mixed"
    return "worse" if worse else "better" if better else "changed"


def fmt_delta(a: float, b: float, digits: int = 2) -> str:
    if abs(b - a) < 10 ** -digits / 2:
        return f"{b:.{digits}f}"
    return f"{b:.{digits}f} ({b - a:+.{digits}f})"


def summary_rows(cases, base, cand) -> list[str]:
    def mean(results, key):
        return float(np.mean([results[c["id"]][key] for c in cases]))

    rows = []
    for key, label, digits in (
        ("wer", "Word error rate", 3),
        ("word_prob", "Mean word probability", 3),
        ("dnsmos_ovrl", "DNSMOS overall", 2),
        ("dnsmos_sig", "DNSMOS signal", 2),
        ("dnsmos_bak", "DNSMOS background", 2),
    ):
        a, b = mean(base, key), mean(cand, key)
        rows.append(f"| {label} | {a:.{digits}f} | {b:.{digits}f} | {b - a:+.{digits}f} |")
    heard = lambda r: sum(r[c["id"]]["wer"] == 0 for c in cases)
    rows.append(f"| Cases heard exactly | {heard(base)} | {heard(cand)} | {heard(cand) - heard(base):+d} |")
    slots = [c for c in cases if c.get("ipa")]
    if slots:
        def ident(r):
            found = [s for c in slots for s in r[c["id"]].get("consonants", [])]
            return sum(s["heard"] == s["expected"] for s in found), len(found), (
                float(np.mean([s["p_correct"] for s in found])) if found else 0.0)
        (ha, n, pa), (hb, _, pb) = ident(base), ident(cand)
        rows.insert(0, f"| Mean probability of the right consonant | {pa:.3f} | {pb:.3f} | {pb - pa:+.3f} |")
        rows.insert(0, f"| **Consonants identified** (of {n}) | {ha} | {hb} | {hb - ha:+d} |")
    targets = [c for c in cases if "target" in c]
    if targets:
        hits = lambda r: sum(target_heard(c, r[c["id"]]) for c in targets)
        rows.insert(0, f"| **Target words heard** (of {len(targets)}) | {hits(base)} | {hits(cand)} | {hits(cand) - hits(base):+d} |")
    return rows


def target_heard(case: dict, result: dict) -> bool:
    return case["target"] in normalize(result["heard"])


def write_report(cases, base_label, base, cand_label, cand, seed: int, listen=None,
                 title="jTalk blind A/B", names=("baseline", "candidate")) -> Path:
    out = WORK / "report"
    if out.exists():
        shutil.rmtree(out)
    (out / "audio").mkdir(parents=True)
    verdicts = {c["id"]: verdict(base[c["id"]], cand[c["id"]], c) for c in cases}
    counts = {v: sum(x == v for x in verdicts.values()) for v in ("same", "changed", "better", "worse", "mixed")}

    lines = [
        "# jTalk automatic scores",
        "",
        f"* Baseline: {base_label}",
        f"* Candidate: {cand_label}",
        f"* Cases: {len(cases)} — " + ", ".join(f"{n} {v}" for v, n in counts.items() if n),
        "",
        "Scores compare jTalk with itself. Use differences between builds, not",
        "absolute values: DNSMOS was trained on recorded speech, so a formant",
        "synthesizer scores low on its scale.",
        "",
        "## Summary",
        "",
        "| Metric | Baseline | Candidate | Change |",
        "| --- | ---: | ---: | ---: |",
        *summary_rows(cases, base, cand),
        "",
        "## Cases",
        "",
        "| Case | Verdict | Heard (candidate) | WER | Word prob | OVRL | SIG | Duration s | Longest gap s |",
        "| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for case in cases:
        a, b = base[case["id"]], cand[case["id"]]
        lines.append(
            f"| {case['id']} | {verdicts[case['id']]} | {b['heard']} | "
            f"{fmt_delta(a['wer'], b['wer'])} | {fmt_delta(a['word_prob'], b['word_prob'])} | "
            f"{fmt_delta(a['dnsmos_ovrl'], b['dnsmos_ovrl'])} | {fmt_delta(a['dnsmos_sig'], b['dnsmos_sig'])} | "
            f"{fmt_delta(a['duration'], b['duration'], 3)} | {fmt_delta(a['longest_gap'], b['longest_gap'], 3)} |"
        )
    slot_cases = [c for c in cases if c.get("ipa")]
    if slot_cases:
        lines += ["", "## Consonant identification", "",
                  "Forced choice among consonants of the same class, scored by a phoneme",
                  "recognizer with no language model. Each cell shows the consonant chosen",
                  "and the probability given to the right one.", "",
                  "| Case | Consonant | Baseline | Candidate | Phones heard (candidate) |",
                  "| --- | --- | --- | --- | --- |"]
        for case in slot_cases:
            a, b = base[case["id"]], cand[case["id"]]
            for i, (x, y) in enumerate(zip(a.get("consonants", []), b.get("consonants", []))):
                cell = lambda s: f"{'✓' if s['heard'] == s['expected'] else '✗ ' + s['heard']} {s['p_correct']:.2f}"
                phones = b.get("phones_heard", "") if i == 0 else ""
                lines.append(f"| {case['id'] if i == 0 else ''} | {x['expected']} | {cell(x)} | {cell(y)} | {phones} |")
    changed_heard = [c for c in cases if base[c["id"]]["heard"] != cand[c["id"]]["heard"]]
    if changed_heard:
        lines += ["", "## Transcripts that changed", ""]
        for case in changed_heard:
            lines += [
                f"* **{case['id']}** — expected “{expected_words(case)}”",
                f"  * baseline: “{base[case['id']]['heard']}”",
                f"  * candidate: “{cand[case['id']]['heard']}”",
            ]
    lines += [
        "",
        "## Acoustics",
        "",
        "| Case | F0 median Hz | F0 range st | Voiced | 4–8 kHz dB | Peak dBFS | Quiet gaps s |",
        "| --- | ---: | ---: | ---: | ---: | ---: | --- |",
    ]
    for case in cases:
        a, b = base[case["id"]], cand[case["id"]]
        lines.append(
            f"| {case['id']} | {fmt_delta(a['f0_median'], b['f0_median'], 1)} | "
            f"{fmt_delta(a['f0_range_st'], b['f0_range_st'], 1)} | "
            f"{fmt_delta(a['voiced_fraction'], b['voiced_fraction'])} | "
            f"{fmt_delta(a['high_band_db'], b['high_band_db'], 1)} | "
            f"{fmt_delta(a['peak_dbfs'], b['peak_dbfs'], 1)} | "
            f"{', '.join(map(str, b['quiet_gaps'])) or '—'} |"
        )
    report = out / "report.md"
    report.write_text("\n".join(lines) + "\n")
    (out / "results.json").write_text(
        json.dumps({"baseline": base_label, "candidate": cand_label, "verdicts": verdicts,
                    "baseline_results": base, "candidate_results": cand}, indent=1)
    )
    write_listening_page(out, cases, base, cand, verdicts, seed, listen, title, names)
    return report


def loudness_matched(src: Path, dst: Path) -> None:
    import pyloudnorm
    import soundfile

    audio, rate = soundfile.read(src, dtype="float64")
    meter = pyloudnorm.Meter(rate)
    padded = np.concatenate([audio, np.zeros(int(0.5 * rate))])  # meter needs ≥ 400 ms
    loudness = meter.integrated_loudness(padded)
    if np.isfinite(loudness):
        audio = audio * 10 ** ((LISTEN_LUFS - loudness) / 20)
    soundfile.write(dst, np.clip(audio, -1, 1), rate, subtype="PCM_16")


def write_listening_page(out, cases, base, cand, verdicts, seed, listen=None,
                         title="jTalk blind A/B", names=("baseline", "candidate")) -> Path:
    """A blind A/B page, in listen/, for the cases whose audio changed.

    The folder holds index.html and its WAV files and can be opened locally
    or published as a page as it stands.
    """
    rng = random.Random(seed)
    folder = out / "listen"
    (folder / "audio").mkdir(parents=True, exist_ok=True)
    trials, key = [], {}
    for case in cases:
        if verdicts[case["id"]] == "same" or (listen and case["id"] not in listen):
            continue
        pair = [("baseline", base[case["id"]]), ("candidate", cand[case["id"]])]
        rng.shuffle(pair)
        key[case["id"]] = {}
        for slot, (who, result) in zip("XY", pair):
            loudness_matched(Path(result["wav"]), folder / "audio" / f"{case['id']}-{slot}.wav")
            key[case["id"]][slot] = who
        trials.append({"id": case["id"], "words": expected_words(case)})
    rng.shuffle(trials)
    intro = (
        f"{len(trials)} lines, two takes each, in random order and matched at "
        f"{LISTEN_LUFS:.0f} LUFS. One take is {html.escape(names[0])} and the other is "
        f"{html.escape(names[1])}. Pick the one you prefer, or Same, then select Reveal "
        "and copy the result back to Claude."
    )
    page = (
        Path(__file__).with_name("listen.html").read_text()
        .replace("__TITLE__", html.escape(title))
        .replace("__INTRO__", intro)
        .replace("__KEY__", json.dumps(key))
        .replace("__TRIALS__", json.dumps(trials, ensure_ascii=False))
        .replace("__NAMES__", json.dumps({"baseline": names[0], "candidate": names[1]}, ensure_ascii=False))
    )
    (folder / "index.html").write_text(page)
    return folder


# --------------------------------------------------------------------------


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    compare = sub.add_parser("compare", help="score two builds and write a report")
    compare.add_argument("--baseline", required=True, help="git revision to compare against")
    compare.add_argument("--candidate", help="git revision (default: the working tree)")
    compare.add_argument("--group", action="append", help="only cases in this group (repeatable)")
    compare.add_argument("--case", action="append", help="only this case id (repeatable)")
    compare.add_argument("--asr-model", default="small.en", help="faster-whisper model (default small.en)")
    compare.add_argument("--seed", type=int, default=0, help="order of the blind A/B page")
    compare.add_argument("--listen", action="append", help="put only this case on the A/B page (repeatable)")
    compare.add_argument("--title", default="jTalk blind A/B", help="title of the A/B page")
    compare.add_argument("--names", default="baseline,candidate",
                         help="what the A/B page calls the two builds, comma separated")
    single = sub.add_parser("run", help="score one build and print its results")
    single.add_argument("--rev", help="git revision (default: the working tree)")
    single.add_argument("--group", action="append")
    single.add_argument("--case", action="append")
    single.add_argument("--asr-model", default="small.en")
    for command in (compare, single):
        command.add_argument("--desktop", action="store_true",
                             help="speak with the desktop app's settings (" + " ".join(DESKTOP_FLAGS) + ")")
        command.add_argument("--flags", default="", help="extra jtalk flags for spoken cases")
    args = parser.parse_args()
    SPEAK_FLAGS.extend((DESKTOP_FLAGS if args.desktop else []) + shlex.split(args.flags))

    cases = load_cases(args.group, args.case)
    if args.command == "run":
        _, label, results = score_build(args.rev, cases, args.asr_model)
        print(f"# {label}")
        for case in cases:
            r = results[case["id"]]
            print(f"{case['id']:<18} wer {r['wer']:.2f}  prob {r['word_prob']:.2f}  "
                  f"ovrl {r['dnsmos_ovrl']:.2f}  sig {r['dnsmos_sig']:.2f}  heard “{r['heard']}”"
                  + ("" if "target" not in case else " ✓" if target_heard(case, r) else " ✗"))
        return

    _, base_label, base = score_build(args.baseline, cases, args.asr_model)
    _, cand_label, cand = score_build(args.candidate, cases, args.asr_model)
    report = write_report(cases, base_label, base, cand_label, cand, args.seed, args.listen,
                          args.title, tuple(args.names.split(",", 1)))
    print(report.read_text())
    print(f"Report: {report}\nListening page: {report.parent / 'listen' / 'index.html'}", file=sys.stderr)


if __name__ == "__main__":
    main()
