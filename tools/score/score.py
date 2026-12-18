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
target/score/report/ as report.md plus listen.html, a blind A/B page that
holds only the cases whose audio changed.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import html
import json
import os
import random
import re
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
METRICS_VERSION = 1  # bump when a metric changes so cached results are rescored

# A change past one of these marks a case as a regression or an improvement.
THRESHOLDS = {
    "wer": 0.0,  # any change in recognized words
    "word_prob": 0.05,
    "dnsmos_ovrl": 0.10,
    "dnsmos_sig": 0.10,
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
    env = dict(os.environ, CARGO_TARGET_DIR=str(WORK / "cargo"))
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
    shutil.copy2(WORK / "cargo" / "release" / "jtalk", binary)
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


def render(binary: Path, case: dict, out: Path) -> None:
    if "text" in case:
        command = [str(binary), "speak", case["text"]]
    else:
        command = [str(binary), "sing", str(ROOT / case["score"])]
    command += [*case.get("flags", []), "--sample-rate", str(RENDER_RATE), "-o", str(out)]
    subprocess.run(command, check=True, capture_output=True)


# --------------------------------------------------------------------------
# Metrics

_whisper = None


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


def measure(path: Path, expected: str, asr_model: str) -> dict:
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
    return {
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
    folder.mkdir(parents=True, exist_ok=True)
    cache_path = folder / "results.json"
    cache = json.loads(cache_path.read_text()) if cache_path.exists() else {}
    results = {}
    for case in cases:
        wav = folder / f"{case['id']}.wav"
        render(binary, case, wav)
        digest = hashlib.sha1(wav.read_bytes()).hexdigest()
        stamp = f"{digest}:{asr_model}:{METRICS_VERSION}:{expected_words(case)}"
        cached = cache.get(case["id"])
        if cached and cached.get("stamp") == stamp:
            results[case["id"]] = cached
            continue
        print(f"  scoring {key} {case['id']}", file=sys.stderr)
        entry = measure(wav, expected_words(case), asr_model)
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
    worse = (
        (hit(a) and not hit(b))
        or
        b["wer"] > a["wer"] + THRESHOLDS["wer"]
        or b["word_prob"] < a["word_prob"] - THRESHOLDS["word_prob"]
        or b["dnsmos_ovrl"] < a["dnsmos_ovrl"] - THRESHOLDS["dnsmos_ovrl"]
        or b["dnsmos_sig"] < a["dnsmos_sig"] - THRESHOLDS["dnsmos_sig"]
    )
    better = (
        (hit(b) and not hit(a))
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
    targets = [c for c in cases if "target" in c]
    if targets:
        hits = lambda r: sum(target_heard(c, r[c["id"]]) for c in targets)
        rows.insert(0, f"| **Target words heard** (of {len(targets)}) | {hits(base)} | {hits(cand)} | {hits(cand) - hits(base):+d} |")
    return rows


def target_heard(case: dict, result: dict) -> bool:
    return case["target"] in normalize(result["heard"])


def write_report(cases, base_label, base, cand_label, cand, seed: int) -> Path:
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
    write_listening_page(out, cases, base, cand, verdicts, seed)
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


def write_listening_page(out, cases, base, cand, verdicts, seed) -> None:
    """A blind A/B page for the cases whose audio changed."""
    rng = random.Random(seed)
    trials = []
    for case in cases:
        if verdicts[case["id"]] == "same":
            continue
        pair = [("baseline", base[case["id"]]), ("candidate", cand[case["id"]])]
        rng.shuffle(pair)
        files = []
        for slot, (who, result) in zip("XY", pair):
            name = f"audio/{case['id']}-{slot}.wav"
            loudness_matched(Path(result["wav"]), out / name)
            data = base64.b64encode((out / name).read_bytes()).decode()
            files.append({"slot": slot, "who": who, "file": f"data:audio/wav;base64,{data}"})
        trials.append({"id": case["id"], "words": expected_words(case), "files": files})
    rng.shuffle(trials)
    body = []
    for t in trials:
        players = "".join(
            f'<div class="take"><b>{f["slot"]}</b><audio controls preload="none" src="{f["file"]}"></audio></div>'
            for f in t["files"]
        )
        choices = "".join(
            f'<label><input type="radio" name="{t["id"]}" value="{v}"> {v}</label>'
            for v in ("X", "Y", "same")
        )
        body.append(
            f'<section data-id="{t["id"]}"><h2>“{html.escape(t["words"])}”</h2>{players}'
            f'<div class="choices">Prefer: {choices}</div></section>'
        )
    key = {t["id"]: {f["slot"]: f["who"] for f in t["files"]} for t in trials}
    page = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>jTalk blind A/B</title>
<style>
body{{font:16px system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;color:#222}}
section{{border-top:1px solid #ddd;padding:1rem 0}} h2{{font-size:1.05rem;margin:.2rem 0 .6rem}}
.take{{display:flex;align-items:center;gap:.6rem;margin:.3rem 0}} .choices label{{margin-right:1rem}}
textarea{{width:100%;height:8rem;font:13px monospace}}
</style></head><body>
<h1>jTalk blind A/B</h1>
<p>{len(trials)} changed lines. X and Y are the baseline and candidate in random order,
matched at {LISTEN_LUFS:.0f} LUFS. Choose the take you prefer, then select <b>Reveal</b>.</p>
{''.join(body) or '<p>No audio changed between the builds.</p>'}
<p><button id="reveal">Reveal</button></p>
<textarea id="result" readonly placeholder="Choices appear here after Reveal"></textarea>
<script>
const key = {json.dumps(key)};
document.getElementById('reveal').onclick = () => {{
  const out = {{}};
  for (const [id, slots] of Object.entries(key)) {{
    const pick = document.querySelector(`input[name="${{id}}"]:checked`);
    out[id] = pick ? (pick.value === 'same' ? 'same' : slots[pick.value]) : null;
  }}
  document.getElementById('result').value = JSON.stringify(out, null, 1);
}};
</script></body></html>
"""
    (out / "listen.html").write_text(page)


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
    single = sub.add_parser("run", help="score one build and print its results")
    single.add_argument("--rev", help="git revision (default: the working tree)")
    single.add_argument("--group", action="append")
    single.add_argument("--case", action="append")
    single.add_argument("--asr-model", default="small.en")
    args = parser.parse_args()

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
    report = write_report(cases, base_label, base, cand_label, cand, args.seed)
    print(report.read_text())
    print(f"Report: {report}\nListening page: {report.parent / 'listen.html'}", file=sys.stderr)


if __name__ == "__main__":
    main()
