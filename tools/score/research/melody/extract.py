"""Per-syllable pitch of the reference voice on jTalk's timing, with the
features jTalk's planner knows. Writes OUT.json: a list of sentences, each a
list of nuclei {start, end, accent, stress, function, word, phrase, punct,
n_phrase_words, ref: [st at 20%, 50%, 80%] or null}, plus phrase ends.

    extract.py CORPUS.txt OUT.json        (from the repo root, HF_HUB_OFFLINE=1)
"""
import sys, json, re, gzip, subprocess, os
from pathlib import Path
import numpy as np
ROOT = Path(__file__).resolve().parents[4]
DUMP = str(ROOT / "target/dumpbuild/release/dump")
GUIDE = str(ROOT / "tools/score/research/guide.py")
VOWELS = set("AA AE AH AO AW AY EH ER EY IH IY OW OY UH UW AX LOT IA EA UA IX EL EM EN".split())
FUNCTION = set("""a am an and are as at be been but by can could did do does for from had has have he her
him his i if in is it its me my of on or our she so than that the their them then they this to us was we
were will with would you your""".split())
CMU = {}
for line in gzip.open(ROOT / "data/cmudict.dict.gz", "rt"):
    w, *ph = line.split("#")[0].split()
    if w not in CMU:
        CMU[w] = [int(p[-1]) for p in ph if p[-1].isdigit()]

def run(*a):
    return subprocess.run([DUMP, *a], capture_output=True, text=True, check=True).stdout

def sentence(text, tmp):
    r = subprocess.run([sys.executable, "-I", GUIDE, text, tmp, "--own-timing"], capture_output=True, text=True)
    if r.returncode:
        return None
    P = np.array([[float(x) for x in l.split()[1:]] for l in open(tmp) if l[0] == "P"])
    base = float(np.median([float(x) for x in run(text, "legacy", "pitch").split()[1::2]]))
    pt, pst = P[:, 0], 12 * np.log2(P[:, 1] / base)
    words = [l.split() for l in run(text, "legacy", "words").splitlines()]
    phones = [l.split() for l in run(text, "legacy").splitlines()]
    # phrases as jTalk splits them
    phrases, start = [], 0
    for m in re.finditer(r"[.?!,;:—]|$", text):
        ws = [w for w in re.split(r"[^\w']+", text[start:m.start()]) if any(c.isalnum() for c in w)]
        if ws:
            phrases.append((ws, m.group() or "\0"))
        start = m.end()
    flat = [(w, pi, p, len(ws)) for pi, (ws, p) in enumerate(phrases) for w in ws]
    if len(flat) != len(words):
        return None
    out, phrase_ends = [], []
    for wi, ((w, pi, punct, nw), (a, b, _)) in enumerate(zip(flat, words)):
        a, b = float(a), float(b)
        nuc = [(float(s), float(e)) for s, e, p in phones if p in VOWELS and float(s) >= a - 1e-6 and float(e) <= b + 1e-6]
        stress = CMU.get(w.lower().strip("'"), [])
        if len(stress) != len(nuc):
            stress = [1] + [0] * (len(nuc) - 1)
        func = nw > 1 and w.lower() in FUNCTION
        caps = len(w) > 1 and w.isupper()
        for (s, e), st in zip(nuc, stress):
            acc = 0.0 if func else {1: 1.0, 2: 0.4}.get(st, 0.0)
            ref = []
            for f in (0.2, 0.5, 0.8):
                t = s + f * (e - s)
                k = np.argmin(abs(pt - t))
                ref.append(float(pst[k]) if abs(pt[k] - t) < 0.03 else None)
            out.append(dict(start=s, end=e, accent=acc * (1.8 if caps else 1.0), stress=st, function=func,
                            word=wi, phrase=pi, punct=punct, n_phrase_words=nw, text=w, ref=ref))
    # reference pitch over the last 60 ms of voicing in each phrase
    return dict(text=text, nuclei=out)

if __name__ == "__main__":
    tmp = "/tmp/claude-0/s/090854493512/scratchpad/extract.guide" if os.path.isdir("/tmp/claude-0") else "extract.guide"
    data, skipped = [], 0
    for text in [l.strip() for l in open(sys.argv[1]) if l.strip()]:
        d = sentence(text, tmp)
        if d is None:
            skipped += 1
        else:
            data.append(d)
    json.dump(data, open(sys.argv[2], "w"))
    print(f"{len(data)} sentences, {sum(len(d['nuclei']) for d in data)} nuclei, {skipped} skipped", file=sys.stderr)
