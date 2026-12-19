import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
import sys, json, re, subprocess, os, glob, hashlib
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import vowels, shape
ROOT = Path(__file__).resolve().parents[3]; SCR = Path(RESEARCH)
BASE = (SCR / "spec-base.rs").read_text()
REF = vowels.vowel_bands(sorted(glob.glob(str(SCR / "ref/line*.wav"))))
def run(consts):
    src = BASE
    for k, v in consts.items():
        src, n = re.subn(rf"^(const {k}: f64 = )[^;]+;", rf"\g<1>{float(v)!r};", src, flags=re.M); assert n == 1, k
    (ROOT / "src/synth.rs").write_text(src)
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target/tune"))
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=ROOT, env=env, check=True)
    (ROOT / "src/synth.rs").write_text(BASE)
    tag = "fit-" + hashlib.sha1(json.dumps(consts, sort_keys=True).encode()).hexdigest()[:8]
    w = SCR / tag; w.write_text(f'#!/bin/sh\nexec {ROOT}/target/tune/release/jtalk "$@" --breath 0.73 --jitter 0 --oversample\n'); w.chmod(0o755)
    shape.render(str(w), tag)
    b = vowels.vowel_bands(sorted(glob.glob(str(SCR / "shape" / tag / "*.wav"))))
    err = sum(abs(x - r) for x, r in zip(b[1:], REF[1:]))
    print(json.dumps(consts), f"err {err:5.1f} ", " ".join(f"{v:5.0f}" for v in b), flush=True)
    return err
print("ref", " ".join(f"{v:5.0f}" for v in REF))
for c in json.loads(sys.argv[1]):
    run(c)
