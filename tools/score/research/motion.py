import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Articulation motion: how often F1/F2 stand still inside voiced speech.

Praat (Burg) formant tracks every 5 ms on voiced, loud frames. For each frame
the F2 slope over +-15 ms is taken. "frozen" is the share of voiced time where
F2 moves under 1.5 Hz/ms (and F1 under 1 Hz/ms); "mean |dF2|" is the median
F2 speed. Arguments are TAG=GLOB; the reference is printed first.
"""
import sys, glob
import numpy as np, parselmouth

def one(path):
    snd = parselmouth.Sound(path).resample(16000)
    fm = snd.to_formant_burg(time_step=0.005, max_number_of_formants=5, maximum_formant=5500)
    pitch = snd.to_pitch(time_step=0.005, pitch_floor=60, pitch_ceiling=400)
    inten = snd.to_intensity(time_step=0.005)
    t = np.arange(fm.xmin + 0.02, fm.xmax - 0.02, 0.005)
    f1 = np.array([fm.get_value_at_time(1, x) for x in t]); f2 = np.array([fm.get_value_at_time(2, x) for x in t])
    f0 = np.array([pitch.get_value_at_time(x) for x in t]); db = np.array([inten.get_value(x) for x in t])
    ok = np.isfinite(f0) & np.isfinite(f1) & np.isfinite(f2) & (db > np.nanmax(db) - 25)
    k = 3  # +-15 ms
    s1 = np.full(len(t), np.nan); s2 = np.full(len(t), np.nan)
    for i in range(k, len(t) - k):
        if ok[i - k: i + k + 1].all():
            s1[i] = abs(f1[i + k] - f1[i - k]) / 30.0; s2[i] = abs(f2[i + k] - f2[i - k]) / 30.0
    m = np.isfinite(s2)
    return s1[m], s2[m]

def show(tag, paths):
    a1 = []; a2 = []
    for p in paths:
        s1, s2 = one(p); a1 += list(s1); a2 += list(s2)
    a1 = np.array(a1); a2 = np.array(a2)
    frozen = np.mean((a2 < 1.5) & (a1 < 1.0))
    print(f"{tag:<12} frozen {frozen:.0%}  median |dF2| {np.median(a2):5.2f} Hz/ms  90th {np.percentile(a2,90):5.2f}  median |dF1| {np.median(a1):4.2f}  frames {len(a2)}", flush=True)

if __name__ == "__main__":
    show("reference", sorted(glob.glob(f"{RESEARCH}/ref/line*.wav")))
    for arg in sys.argv[1:]:
        tag, pat = arg.split("=", 1)
        show(tag, sorted(glob.glob(pat)))
