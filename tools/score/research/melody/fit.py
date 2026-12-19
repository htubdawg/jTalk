"""Fit a per-syllable speech melody to the reference (see extract.py).

    fit.py TRAIN.json TEST.json [--rust]

Each syllable's pitch, in semitones from jTalk's speaking pitch, at 20, 50
and 80% of its vowel is a sum of weights for: phrase type × role (before,
at or after the last accent) × syllable class, the accent count so far, the
distance to the next accent, phrase-initial and later-phrase flags, and the
position in the sentence. Prints held-out RMSE against the legacy contour.
"""
import sys, json, subprocess
import numpy as np
from pathlib import Path
DUMP = str(Path(__file__).resolve().parents[4] / "target/dumpbuild/release/dump")
WH = set("who whom whose what which when where why how".split())
AUX = set("am are is was were do does did can could will would shall should may might must have has had".split())

def features(sent):
    nuc = sent["nuclei"]; dur = max(n["end"] for n in nuc)
    out = []
    for p in sorted(set(n["phrase"] for n in nuc)):
        idx = [i for i, n in enumerate(nuc) if n["phrase"] == p]
        ph = [nuc[i] for i in idx]
        punct = ph[0]["punct"]
        words = [n["text"].lower() for n in ph]
        first_words = []
        for n in ph:
            if not first_words or first_words[-1] != n["word"]:
                first_words.append(n["word"])
        wtext = {n["word"]: n["text"].lower() for n in ph}
        w0, w1 = (wtext[first_words[0]], wtext[first_words[1]] if len(first_words) > 1 else "")
        if punct in ",;:—": t = "C"
        elif punct == "?": t = "W" if (w0 in WH and w1 in AUX) else "Q"
        else: t = "S"
        acc = [n["accent"] >= 1.0 for n in ph]
        nuclear = max([i for i, a in enumerate(acc) if a], default=len(ph) - 1)
        for j, n in enumerate(ph):
            role = "pre" if j < nuclear else ("nuc" if j == nuclear else "post")
            cls = "A" if acc[j] else ("S" if n["accent"] > 0 else ("F" if n["function"] else "U"))
            f = {f"{t}-{role}-{cls}": 1.0}
            k = sum(acc[:j])
            if acc[j] and role == "pre" and k: f[f"k{min(k, 2)}"] = 1.0
            if not acc[j] and role == "pre":
                nxt = next(i for i in range(j, len(ph)) if acc[i] or i == nuclear) - j
                f[f"n{min(nxt, 3)}"] = 1.0
            if j == 0: f["first"] = 1.0
            if p > 0: f["later"] = 1.0
            p0 = ph[0]["start"]; p1 = max(m["end"] for m in ph)
            f["pos"] = (n["start"] - p0) / max(p1 - p0, 1e-6)
            out.append(f)
    return out

def matrix(data, names=None):
    F, Y = [], []
    for s in data:
        F += features(s); Y += [n["ref"] for n in s["nuclei"]]
    names = names or sorted({k for f in F for k in f})
    X = np.array([[f.get(k, 0.0) for k in names] for f in F])
    return X, Y, names

def fit(X, y, alpha=0.5):
    return np.linalg.solve(X.T @ X + alpha * np.eye(X.shape[1]), X.T @ y)

def legacy(data):
    """The legacy planner's targets at the same instants."""
    out = []
    for s in data:
        p = np.array(subprocess.run([DUMP, s["text"], "legacy", "pitch"], capture_output=True, text=True).stdout.split(), float).reshape(-1, 2)
        base = np.median(p[:, 1])
        for n in s["nuclei"]:
            out.append([12 * np.log2(np.interp(n["start"] + f * (n["end"] - n["start"]), p[:, 0], p[:, 1]) / base) for f in (0.2, 0.5, 0.8)])
    return out

if __name__ == "__main__":
    train, test = (json.load(open(a)) for a in sys.argv[1:3])
    X, Y, names = matrix(train)
    Xt, Yt, _ = matrix(test, names)
    W = []
    leg = legacy(test)
    for k in range(3):
        m = np.array([y[k] is not None for y in Y]); y = np.array([v[k] for v, ok in zip(Y, m) if ok])
        w = fit(X[m], y); W.append(w)
        mt = np.array([y[k] is not None for y in Yt]); yt = np.array([v[k] for v, ok in zip(Yt, mt) if ok])
        pred = Xt[mt] @ w
        lg = np.array([l[k] for l, ok in zip(leg, mt) if ok])
        r = lambda a: np.sqrt(np.mean((a - yt) ** 2))
        print(f"point {k}: held-out RMSE fitted {r(pred):.2f} st, legacy {r(lg):.2f}, flat {r(np.full_like(yt, np.mean(y))):.2f}; train {np.sqrt(np.mean((X[m]@w-y)**2)):.2f}; corr fitted {np.corrcoef(pred,yt)[0,1]:.2f} legacy {np.corrcoef(lg,yt)[0,1]:.2f}")
    W = np.array(W)
    for n, w in zip(names, W.T):
        print(f"{n:16}", " ".join(f"{v:+6.2f}" for v in w))
    json.dump(dict(names=names, weights=W.tolist()), open(str(Path(sys.argv[1]).with_suffix(".model.json")), "w"))
