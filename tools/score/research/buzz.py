import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Harmonic peak-to-valley depth per band on voiced frames: high = buzzy/kazoo."""
import sys, glob
import numpy as np, soundfile as sf, librosa
SR = 22050
BANDS = [(500, 1500), (1500, 2500), (2500, 3500), (3500, 5000), (5000, 7000)]
def depth(paths):
    out = {b: [] for b in BANDS}
    for p in paths:
        y, sr = sf.read(p); y = librosa.resample(y, orig_sr=sr, target_sr=SR)
        f0, vflag, _ = librosa.pyin(y, fmin=70, fmax=300, sr=SR, frame_length=2048, hop_length=512)
        S = np.abs(librosa.stft(y, n_fft=2048, hop_length=512))
        f = librosa.fft_frequencies(sr=SR, n_fft=2048)
        tot = S.sum(0); loud = 20 * np.log10(tot / tot.max() + 1e-12) > -20
        for t in np.flatnonzero(vflag & loud[: len(vflag)]):
            hz = f0[t]
            if not np.isfinite(hz):
                continue
            mag = 20 * np.log10(S[:, t] + 1e-9)
            for a, b in BANDS:
                ds = []
                for k in range(int(a / hz) + 1, int(b / hz)):
                    peak = mag[np.argmin(abs(f - k * hz))]
                    valley = mag[np.argmin(abs(f - (k + 0.5) * hz))]
                    ds.append(peak - valley)
                if ds:
                    out[(a, b)].append(np.median(ds))
    return [np.mean(out[b]) for b in BANDS]
if __name__ == "__main__":
    print("band".ljust(10), " ".join(f"{a/1000:.1f}-{b/1000:.1f}k" for a, b in BANDS))
    for arg in sys.argv[1:]:
        tag, pat = arg.split("=", 1)
        print(tag.ljust(10), " ".join(f"{v:8.1f}" for v in depth(sorted(glob.glob(pat)))))
