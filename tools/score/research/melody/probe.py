"""Probe: render score cases through the dump helper with altered pitch
contours and print the phoneme recognizer's probability for each consonant.

    probe.py SCRATCH_DIR CASE_ID,CASE_ID,...   (from the repo root)

Needs target/dumpbuild-old (a dump build of an earlier revision) for "old".
"""
import sys, subprocess, tomllib, numpy as np, soundfile as sf, librosa
sys.path.insert(0, "tools/score"); import score
KEY = "p_correct"
NEW, OLD = "target/dumpbuild/release/dump", "target/dumpbuild-old/release/dump"
N = sys.argv[1]
cases = {c["id"]: c for c in tomllib.load(open("tools/score/cases.toml", "rb"))["case"]}
def run(b, *a): return subprocess.run([b, *a], capture_output=True, text=True, check=True).stdout
def pitch(b, t): return np.array(run(b, t, "legacy", "pitch").split(), float).reshape(-1, 2)
def render(text, P, out):
    words = run(NEW, text, "legacy", "words").split("\n")
    g = "".join(f"W {w.split()[0]} {w.split()[1]}\n" for w in words if w.strip())
    g += "".join(f"P {t:.4f} {h:.2f}\n" for t, h in P)
    g += f"D {P[-1,0] + 0.2:.4f}\n"
    open(f"{N}/p.guide", "w").write(g)
    run(NEW, text, "legacy", "render", f"{N}/p.guide", out)
    y, sr = sf.read(out); return librosa.resample(y, orig_sr=sr, target_sr=16000)
ids = sys.argv[2].split(",")
def word_span(t, target):
    for w in run(NEW, t, "legacy", "words").splitlines():
        a, b, x = w.split()
        if x.lower().strip(".") == target: return float(a), float(b)
def flatten(P, a, b, mode):
    P = P.copy(); m = (P[:, 0] >= a) & (P[:, 0] <= b)
    inside = np.interp((a + b) / 2, P[:, 0], P[:, 1])
    if mode == "word": P[m, 1] = inside; P = np.vstack([P, [[a, inside], [b, inside]]])
    if mode == "rest": P[~m, 1] = inside
    if mode == "before": P[P[:, 0] < a, 1] = inside
    if mode == "after": P[P[:, 0] > b, 1] = inside
    return P[np.argsort(P[:, 0], kind="stable")]
TARGET = {}
variants = {
    "old": lambda t: pitch(OLD, t),
    "new": lambda t: pitch(NEW, t),
    "word flat": lambda t: flatten(pitch(NEW, t), *word_span(t, TARGET[t]), "word"),
    "rest flat": lambda t: flatten(pitch(NEW, t), *word_span(t, TARGET[t]), "rest"),
    "before flat": lambda t: flatten(pitch(NEW, t), *word_span(t, TARGET[t]), "before"),
    "after flat": lambda t: flatten(pitch(NEW, t), *word_span(t, TARGET[t]), "after"),
    "new-3st": lambda t: pitch(NEW, t) * [1, 2 ** (-3 / 12)],
    "new x0.5": lambda t: (lambda p: np.c_[p[:, 0], np.exp(np.log(p[:, 1]).mean() + 0.5 * (np.log(p[:, 1]) - np.log(p[:, 1]).mean()))])(pitch(NEW, t)),
    "flat 140": lambda t: np.c_[pitch(NEW, t)[:, 0], np.full(len(pitch(NEW, t)), 140.0)],
}
for name, f in [(k, variants[k]) for k in ("new",)]:
    probs = []
    for i in ids:
        c = cases[i]; TARGET[c["text"]] = c["target"]; y = render(c["text"], f(c["text"]), f"{N}/p.wav")
        r = score.identify_consonants(y, c["ipa"])["consonants"]
        probs += [f"{x['expected']}:{x[KEY]:.2f}" for x in r]
    print(f"{name:9}", " ".join(probs), flush=True)
