import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Measures of sentence flow against the reference voice.

Each argument is TAG=GLOB of WAV files; the reference (ref/line*.wav) is
always printed first. Columns:
  breaks/s   voiced runs started per second of speech (voicing interruptions)
  jump st    median pitch step, in semitones, where voicing resumes after a
             gap under 150 ms (a choppy voice restarts on a different note)
  jerk st    mean absolute second difference of pitch inside voiced runs
  f0 sd st   pitch spread in semitones
  flux       median and 90th percentile of the frame-to-frame MFCC change
             (abrupt spectral jumps between sounds)
  npvi       normalised pairwise variability of voiced-run durations (rhythm)
  rate       voiced runs per second of total duration
"""
import sys, glob
import numpy as np, soundfile as sf, librosa
SR = 16000
HOP = 160  # 10 ms

def one(path):
    y, sr = sf.read(path)
    if y.ndim > 1:
        y = y.mean(1)
    y = librosa.resample(y, orig_sr=sr, target_sr=SR)
    y = y / (np.abs(y).max() + 1e-9)
    rms = librosa.feature.rms(y=y, frame_length=400, hop_length=HOP)[0]
    db = 20 * np.log10(rms / rms.max() + 1e-9)
    on = np.flatnonzero(db > -35)
    a, b = on[0], on[-1] + 1
    f0, vflag, _ = librosa.pyin(y, fmin=60, fmax=400, sr=SR, frame_length=1024, hop_length=HOP)
    f0, vflag, db = f0[a:b], vflag[a:b], db[a:b]
    n = min(len(f0), len(db)); f0, vflag, db = f0[:n], vflag[:n], db[:n]
    st = 12 * np.log2(np.where(vflag, f0, np.nan) / 100.0)
    # voiced runs
    runs, start = [], None
    for i, v in enumerate(vflag):
        if v and start is None:
            start = i
        if not v and start is not None:
            runs.append((start, i)); start = None
    if start is not None:
        runs.append((start, len(vflag)))
    runs = [r for r in runs if r[1] - r[0] >= 3]
    dur = n * HOP / SR
    speech = max(np.mean(db > -30) * dur, 1e-3)
    jumps, jerk = [], []
    for (s0, e0), (s1, e1) in zip(runs, runs[1:]):
        if (s1 - e0) * HOP / SR < 0.15:
            p0 = np.nanmedian(st[max(s0, e0 - 3):e0]); p1 = np.nanmedian(st[s1:s1 + 3])
            if np.isfinite(p0) and np.isfinite(p1):
                jumps.append(abs(p1 - p0))
    for s, e in runs:
        seg = st[s:e]
        seg = seg[np.isfinite(seg)]
        if len(seg) > 4:
            jerk.extend(np.abs(np.diff(seg, 2)))
    d = np.array([(e - s) for s, e in runs], float)
    npvi = 100 * np.mean(np.abs(np.diff(d)) / ((d[1:] + d[:-1]) / 2)) if len(d) > 2 else np.nan
    m = librosa.feature.mfcc(y=y, sr=SR, n_mfcc=13, hop_length=HOP, n_fft=512)[1:, a:b]
    loud = db[: m.shape[1]] > -30
    flux = np.linalg.norm(np.diff(m, axis=1), axis=0)[loud[1:]]
    return dict(breaks=len(runs) / speech, jump=np.median(jumps) if jumps else np.nan,
                jerk=np.mean(jerk), sd=np.nanstd(st), flux50=np.median(flux), flux90=np.percentile(flux, 90),
                npvi=npvi, rate=len(runs) / dur, dur=dur)

def show(tag, paths):
    rows = [one(p) for p in paths]
    m = {k: np.nanmean([r[k] for r in rows]) for k in rows[0]}
    print(f"{tag:<14} breaks/s {m['breaks']:5.2f}  jump {m['jump']:5.2f}  jerk {m['jerk']:5.3f}  "
          f"f0sd {m['sd']:5.2f}  flux {m['flux50']:5.1f}/{m['flux90']:5.1f}  npvi {m['npvi']:5.1f}  "
          f"rate {m['rate']:4.2f}  dur {m['dur']:4.2f}", flush=True)

if __name__ == "__main__":
    show("reference", sorted(glob.glob(f"{RESEARCH}/ref/line*.wav")))
    for arg in sys.argv[1:]:
        tag, pat = arg.split("=", 1)
        show(tag, sorted(glob.glob(pat)))
