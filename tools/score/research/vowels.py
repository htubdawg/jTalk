import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Spectrum of voiced, vowel-like frames only (high harmonicity), averaged."""
import sys
import numpy as np, soundfile as sf, librosa
SR = 22050
BANDS = [(0, 1000), (1000, 2000), (2000, 3000), (3000, 4000), (4000, 5000), (5000, 6000), (6000, 8000)]
def vowel_bands(paths):
    acc = []
    for p in paths:
        y, sr = sf.read(p); y = librosa.resample(y, orig_sr=sr, target_sr=SR)
        S = np.abs(librosa.stft(y, n_fft=1024, hop_length=256)) ** 2
        f = librosa.fft_frequencies(sr=SR, n_fft=1024)
        low = S[(f > 100) & (f < 1000)].sum(0); high = S[f > 4000].sum(0); tot = S.sum(0)
        db = 10 * np.log10(tot / tot.max() + 1e-12)
        vowel = (db > -15) & (low > 0.6 * tot)   # loud and dominated by low formants
        acc.append(S[:, vowel])
    P = np.concatenate(acc, 1).mean(1); P = P / P.max()
    return [10 * np.log10(P[(f >= a) & (f < b)].max()) for a, b in BANDS]
if __name__ == "__main__":
    for arg in sys.argv[1:]:
        tag, pat = arg.split("=", 1)
        import glob
        print(tag.ljust(10), " ".join(f"{a//1000}-{b//1000}k:{v:5.0f}" for (a, b), v in zip(BANDS, vowel_bands(sorted(glob.glob(pat))))))
