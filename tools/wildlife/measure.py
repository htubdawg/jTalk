"""Measure animal calls in recordings or renders, and compare the two.

Each file is split into calls (events) by its loudness envelope. For each
call the tool measures:

  duration    seconds
  f0          median fundamental, Hz (pYIN), voiced calls only
  f0_span     semitones between the 10th and 90th percentile pitch
  hnr         harmonic-to-noise ratio, dB (autocorrelation, Boersma 1993)
  dominant    frequency of the strongest spectral peak above --floor, Hz
  centroid    spectral centroid above --floor, Hz
  attack      seconds from onset to the loudest frame
  am_rate     strongest amplitude modulation 5-120 Hz (pulse/syllable rate)

and per file the inter-onset interval of its calls (ioi).

    python measure.py summary DIR [--fmin 100 --fmax 2000]
    python measure.py compare REF_DIR RENDER_DIR [--fmin ... --fmax ...]

`compare` prints, for each measure, the references' quartiles and the
renders' median, and marks a pass when the render median is inside the
references' middle half and its call-to-call spread is 0.5-2x theirs
(plan section 7).
"""

import argparse
import json
import pathlib
import sys

import numpy as np
import soundfile as sf
import scipy.signal as signal
import librosa

RATE = 22050
SPECTRAL_FLOOR = 250.0
FRAME = 0.01


def load(path):
    audio, rate = sf.read(path, always_2d=True)
    audio = audio.mean(axis=1)
    if rate != RATE:
        audio = librosa.resample(audio, orig_sr=rate, target_sr=RATE)
    return audio.astype(np.float64)


def envelope(audio, frame=FRAME):
    hop = int(frame * RATE)
    count = len(audio) // hop
    frames = audio[: count * hop].reshape(count, hop)
    return np.sqrt((frames**2).mean(axis=1) + 1e-12)


def events(audio, min_len=0.04, merge_gap=0.03, drop_db=20.0):
    """Calls: runs of frames above max(peak − drop_db, noise floor + 8 dB)."""
    env_db = 20 * np.log10(envelope(audio))
    floor = np.percentile(env_db, 10)
    threshold = max(env_db.max() - drop_db, floor + 8.0)
    active = env_db > threshold
    runs = []
    start = None
    for index, on in enumerate(active):
        if on and start is None:
            start = index
        elif not on and start is not None:
            runs.append([start, index])
            start = None
    if start is not None:
        runs.append([start, len(active)])
    merged = []
    for run in runs:
        if merged and (run[0] - merged[-1][1]) * FRAME < merge_gap:
            merged[-1][1] = run[1]
        else:
            merged.append(run)
    return [
        (a * FRAME, b * FRAME)
        for a, b in merged
        if (b - a) * FRAME >= min_len
    ]


def hnr(segment, fmin, fmax):
    """Median frame HNR from the normalized autocorrelation peak."""
    size = int(0.04 * RATE)
    hop = size // 2
    values = []
    window = np.hanning(size)
    window_ac = np.correlate(window, window, "full")[size - 1 :]
    low, high = int(RATE / fmax), min(int(RATE / fmin), size - 1)
    for start in range(0, len(segment) - size, hop):
        frame = segment[start : start + size]
        frame = (frame - frame.mean()) * window
        ac = np.correlate(frame, frame, "full")[size - 1 :]
        if ac[0] <= 0:
            continue
        ac = ac / ac[0] / np.maximum(window_ac / window_ac[0], 1e-3)
        if high <= low:
            continue
        r = np.clip(ac[low:high].max(), 1e-4, 0.9999)
        values.append(10 * np.log10(r / (1 - r)))
    return float(np.median(values)) if values else float("nan")


def am_rate(segment):
    """Strongest envelope modulation between 5 and 120 Hz."""
    env = envelope(segment, 0.002)
    if len(env) < 64:
        return float("nan")
    env = env - env.mean()
    spectrum = np.abs(np.fft.rfft(env * np.hanning(len(env)), n=4096))
    freqs = np.fft.rfftfreq(4096, d=0.002)
    band = (freqs >= 5) & (freqs <= 120)
    return float(freqs[band][np.argmax(spectrum[band])])


def measure_event(segment, fmin, fmax, pitch=True):
    out = {"duration": len(segment) / RATE}
    spectrum = np.abs(np.fft.rfft(segment * np.hanning(len(segment)), n=1 << 15)) ** 2
    freqs = np.fft.rfftfreq(1 << 15, 1 / RATE)
    # Room rumble and handling noise in field recordings sit below a few
    # hundred hertz and would drag the spectral measures down.
    band = freqs > SPECTRAL_FLOOR
    out["dominant"] = float(freqs[band][np.argmax(spectrum[band])])
    out["centroid"] = float((freqs[band] * spectrum[band]).sum() / spectrum[band].sum())
    env = envelope(segment)
    out["attack"] = float(np.argmax(env) * FRAME)
    out["am_rate"] = am_rate(segment)
    if pitch:
        out["hnr"] = hnr(segment, fmin, fmax)
        if len(segment) >= 2048:
            f0, voiced, _ = librosa.pyin(
                segment, fmin=fmin, fmax=fmax, sr=RATE, frame_length=2048
            )
            f0 = f0[voiced & np.isfinite(f0)]
            if len(f0) >= 3:
                out["f0"] = float(np.median(f0))
                lo, hi = np.percentile(f0, [10, 90])
                out["f0_span"] = float(12 * np.log2(hi / lo))
    return out


def measure_file(path, fmin, fmax, pitch=True, drop_db=20.0, min_len=0.04):
    audio = load(path)
    found = events(audio, min_len=min_len, drop_db=drop_db)
    calls = []
    for start, end in found:
        segment = audio[int(start * RATE) : int(end * RATE)]
        calls.append(measure_event(segment, fmin, fmax, pitch))
    onsets = [start for start, _ in found]
    iois = list(np.diff(onsets)) if len(onsets) > 1 else []
    return {"file": str(path), "calls": calls, "ioi": iois}


KEYS = ["duration", "f0", "f0_span", "hnr", "dominant", "centroid", "attack", "am_rate", "ioi"]


def gather(directory, fmin, fmax, pitch, drop_db, min_len=0.04):
    files = sorted(
        p
        for p in pathlib.Path(directory).rglob("*")
        if p.suffix.lower() in {".wav", ".aif", ".aiff", ".flac", ".ogg"}
    )
    values = {key: [] for key in KEYS}
    per_file_cv = {key: [] for key in KEYS}
    for path in files:
        result = measure_file(path, fmin, fmax, pitch, drop_db, min_len)
        values["ioi"].extend(v for v in result["ioi"] if v < 3.0)
        for key in KEYS[:-1]:
            column = [c[key] for c in result["calls"] if key in c and np.isfinite(c[key])]
            values[key].extend(column)
            if len(column) >= 2 and np.mean(column) > 0:
                per_file_cv[key].append(np.std(column) / abs(np.mean(column)))
    return files, values


def stats(column):
    column = np.asarray(column, dtype=float)
    column = column[np.isfinite(column)]
    if len(column) == 0:
        return None
    q1, q2, q3 = np.percentile(column, [25, 50, 75])
    return {"n": int(len(column)), "q1": q1, "median": q2, "q3": q3, "iqr": q3 - q1}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mode", choices=["summary", "compare"])
    parser.add_argument("dirs", nargs="+")
    parser.add_argument("--fmin", type=float, default=100.0)
    parser.add_argument("--fmax", type=float, default=2000.0)
    parser.add_argument("--no-pitch", action="store_true", help="skip f0 and HNR (insects)")
    parser.add_argument("--drop-db", type=float, default=20.0, help="event threshold below the file peak")
    parser.add_argument("--min-dur", type=float, default=0.04, help="shortest call, seconds")
    parser.add_argument("--json", help="write the reference quartiles here")
    parser.add_argument("--floor", type=float, default=250.0, help="ignore spectrum below this, Hz")
    args = parser.parse_args()
    global SPECTRAL_FLOOR
    SPECTRAL_FLOOR = args.floor
    pitch = not args.no_pitch

    ref_files, ref = gather(args.dirs[0], args.fmin, args.fmax, pitch, args.drop_db, args.min_dur)
    ref_stats = {key: stats(ref[key]) for key in KEYS}
    if args.json:
        pathlib.Path(args.json).write_text(json.dumps(ref_stats, indent=1))
    if args.mode == "summary":
        print(f"{len(ref_files)} files")
        for key in KEYS:
            s = ref_stats[key]
            if s:
                print(f"{key:9s} n={s['n']:4d}  q1 {s['q1']:9.3f}  median {s['median']:9.3f}  q3 {s['q3']:9.3f}")
        return

    ren_files, ren = gather(args.dirs[1], args.fmin, args.fmax, pitch, args.drop_db, args.min_dur)
    print(f"references: {len(ref_files)} files; renders: {len(ren_files)} files")
    print(f"{'measure':9s} {'ref q1':>9s} {'ref med':>9s} {'ref q3':>9s} {'render':>9s}  {'spread':>6s}  verdict")
    failures = 0
    for key in KEYS:
        r, s = ref_stats[key], stats(ren[key])
        if not r or not s:
            continue
        inside = r["q1"] <= s["median"] <= r["q3"]
        spread = s["iqr"] / r["iqr"] if r["iqr"] > 0 else float("nan")
        spread_ok = 0.5 <= spread <= 2.0
        verdict = "pass" if inside and spread_ok else ("spread" if inside else "MISS")
        failures += verdict != "pass"
        print(f"{key:9s} {r['q1']:9.3f} {r['median']:9.3f} {r['q3']:9.3f} {s['median']:9.3f}  {spread:6.2f}  {verdict}")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
