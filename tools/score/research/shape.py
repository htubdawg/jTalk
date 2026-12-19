import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Compare loudness flow and tone balance of renders against a reference voice."""
import sys, subprocess
from pathlib import Path
import numpy as np, soundfile as sf, librosa, scipy.signal as ss
SCR = Path(RESEARCH)
LINES = [
    "We need to pack the tent and the food before sunset.",
    "My mom made noodles on Monday morning. Let me know when you are ready.",
    "The bridge to the north is out, so we will have to cross the river before the storm comes in tonight.",
    "Put the box on the table and close the door.",
    "If you follow the path along the water, you will find the old mill just past the second gate.",
    "Where did you find the map?",
]
SR = 22050
BANDS = [(0, 300), (300, 1000), (1000, 2000), (2000, 4000), (4000, 8000)]

def stats(path):
    y, sr = sf.read(path)
    y = librosa.resample(y, orig_sr=sr, target_sr=SR)
    y = y / np.abs(y).max()
    hop = 110
    rms = librosa.feature.rms(y=y, frame_length=441, hop_length=hop)[0]
    db = 20 * np.log10(rms / rms.max() + 1e-9)
    on = np.flatnonzero(db > -40)
    db = db[on[0]: on[-1] + 1]
    slope = np.abs(np.diff(db)) / (hop / SR)  # dB per second
    S = np.abs(librosa.stft(y, n_fft=1024, hop_length=hop)) ** 2
    f = librosa.fft_frequencies(sr=SR, n_fft=1024)
    loud = 10 * np.log10(S.sum(0) / S.sum(0).max() + 1e-12) > -25
    P = S[:, loud].mean(1); tot = P.sum()
    band = [10 * np.log10(P[(f >= a) & (f < b)].sum() / tot) for a, b in BANDS]
    return {
        "quiet": float(np.mean(db < -35)),          # share of the phrase near silence
        "dips": float(np.mean(db < -20)),
        "steep": float(np.mean(slope > 400)),       # share of very abrupt level changes
        "band": band,
    }

def mean(paths):
    s = [stats(p) for p in paths]
    return {k: (np.mean([x[k] for x in s], axis=0)) for k in s[0]}

def reference():
    out = []
    for i, line in enumerate(LINES):
        p = SCR / "ref" / f"line{i}.wav"
        if not p.exists():
            subprocess.run([sys.executable, "-m", "piper", "-m", str(SCR / "ref" / "en_US-lessac-medium.onnx"), "-f", str(p)],
                           input=line.encode(), check=True, capture_output=True)
        out.append(p)
    return out

def render(wrapper, tag):
    d = SCR / "shape" / tag; d.mkdir(parents=True, exist_ok=True)
    out = []
    for i, line in enumerate(LINES):
        p = d / f"line{i}.wav"
        subprocess.run([wrapper, "speak", line, "-o", str(p)], check=True)
        out.append(p)
    return out

def show(tag, m):
    print(f"{tag:<16} quiet {m['quiet']:.0%}  dips {m['dips']:.0%}  steep {m['steep']:.1%}  bands " +
          " ".join(f"{b:6.1f}" for b in m["band"]), flush=True)

if __name__ == "__main__":
    show("reference", mean(reference()))
    for arg in sys.argv[1:]:
        tag, wrapper = arg.split("=", 1)
        show(tag, mean(render(wrapper, tag)))
