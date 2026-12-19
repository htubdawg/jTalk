import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Write a guide file that gives a jTalk plan the reference voice's phrasing.

    guide.py "TEXT" OUT.guide [--range K] [--wav OUT.wav]

Word timing and pauses come from the reference voice's phoneme alignments
(a space is split between its neighbours, so words inside a phrase abut;
punctuation and sentence edges become pauses). Pitch comes from the
reference audio: semitones around its median, scaled by K (default 1) and
re-centred on jTalk's own planned median. The guide is read by the research
renderer in tools/score/research/dump (`dump TEXT legacy render GUIDE OUT.wav`).
"""
import sys, subprocess, argparse, warnings
import numpy as np, librosa
warnings.filterwarnings("ignore")
from piper_tts import PiperVoice

DUMP = str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "dumpbuild" / "release" / "dump")

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("text"); ap.add_argument("out")
    ap.add_argument("--range", type=float, default=1.0); ap.add_argument("--wav")
    ap.add_argument("--own-timing", action="store_true", help="keep jTalk's word timing; warp the pitch onto it word by word")
    a = ap.parse_args()
    v = PiperVoice.load(f"{RESEARCH}/ref/en_US-lessac-medium.onnx", include_alignments=True)
    toks, audio, sr = [], [], 22050
    for ch in v.synthesize(a.text, include_alignments=True):
        sr = ch.sample_rate
        toks += [(al.phoneme, int(al.num_samples) / sr) for al in ch.phoneme_alignments]
        audio.append(ch.audio_float_array)
    y = np.concatenate(audio)
    if a.wav:
        import soundfile as sf; sf.write(a.wav, y, sr)
    # words: [start, end]; a space is split in half between its neighbours,
    # so words inside a phrase touch. Punctuation and sentence edges are pauses.
    words, t, cur, joined = [], 0.0, None, False
    for ph, d in toks:
        if ph in "^$,.?!;:_":
            if cur: words.append(cur); cur = None
            joined = False
        elif ph == " ":
            if cur: cur[1] = t + d / 2; words.append(cur); cur = None; joined = True
        else:
            if cur is None:
                cur = [t - d_space / 2 if joined else t, t]; joined = False
            cur[1] = t + d
        d_space = d
        t += d
    if cur: words.append(cur)
    t0 = words[0][0]
    words = [(s - t0, e - t0) for s, e in words]
    # pitch
    f0, vflag, _ = librosa.pyin(y, fmin=60, fmax=400, sr=sr, frame_length=2048, hop_length=int(sr * 0.01))
    times = np.arange(len(f0)) * 0.01 - t0
    st = 12 * np.log2(f0 / np.nanmedian(f0[vflag]))
    plan = subprocess.run([DUMP, a.text, "legacy", "pitch"], capture_output=True, text=True, check=True).stdout.split()
    base = float(np.median([float(x) for x in plan[1::2]]))
    if a.own_timing:
        cues = subprocess.run([DUMP, a.text, "legacy", "words"], capture_output=True, text=True, check=True).stdout.split("\n")
        cues = [tuple(map(float, c.split()[:2])) for c in cues if c.strip()]
        assert len(cues) == len(words), (len(cues), len(words))
        def warp(t):
            for (s, e), (cs, ce) in zip(words, cues):
                if t <= e:
                    return cs + max(t - s, 0.0) / (e - s) * (ce - cs) if t >= s else None
            return None
        warped = [(warp(times[k]), k) for k in range(len(f0))]
        with open(a.out, "w") as f:
            for cs, ce in cues:
                f.write(f"W {cs:.4f} {ce:.4f}\n")
            last = -1.0
            for t, k in warped[::2]:
                if t is not None and t > last and vflag[k] and np.isfinite(st[k]):
                    f.write(f"P {t:.4f} {base * 2 ** (a.range * st[k] / 12):.2f}\n"); last = t
            dur = subprocess.run([DUMP, a.text, "legacy", "pitch"], capture_output=True, text=True, check=True).stdout.split()
            f.write(f"D {float(dur[-2]) + 0.25:.4f}\n")
        return
    with open(a.out, "w") as f:
        for s, e in words:
            f.write(f"W {s:.4f} {e:.4f}\n")
        for k in range(0, len(f0), 2):
            if vflag[k] and np.isfinite(st[k]) and times[k] >= 0:
                f.write(f"P {times[k]:.4f} {base * 2 ** (a.range * st[k] / 12):.2f}\n")
        f.write(f"D {words[-1][1] + 0.25:.4f}\n")
    print(f"{len(words)} words, base {base:.0f} Hz, pitch sd {np.nanstd(st[vflag]):.1f} st", file=sys.stderr)

if __name__ == "__main__":
    main()
