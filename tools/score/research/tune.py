import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Patch constants in src/synth.rs, build, render dialogue lines, score."""
import json, os, re, subprocess, sys, hashlib
from pathlib import Path
import numpy as np
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "score"))
import score  # our own harness
SCR = Path(RESEARCH)
BASE = (SCR / "tune-base.rs").read_text()
LINES = [
    "You found the map.", "Did you find the map?", "Where did you find the map?",
    "When we get there, look for the red sign.", "Red, green, and blue.",
    "Stay with me. Can you hear me?",
    "The bridge to the north is out, so we will have to cross the river before the storm comes in tonight.",
    "We need to pack the tent and the food before sunset.",
    "My mom made noodles on Monday morning. Let me know when you are ready.",
    "Put the box on the table and close the door.",
    "If you follow the path along the water, you will find the old mill just past the second gate.",
    "I left the keys in the car, so we have to walk back to the house.",
]
FLAGS = ["--breath", "0.73", "--jitter", "0", "--oversample"]
CACHE = SCR / "tune-cache.json"

def run(consts: dict) -> dict:
    cache = json.loads(CACHE.read_text()) if CACHE.exists() else {}
    key = hashlib.sha1(BASE.encode()).hexdigest()[:8] + json.dumps(consts, sort_keys=True)
    if key in cache:
        return cache[key]
    src = BASE
    for name, value in consts.items():
        src, n = re.subn(rf"^(const {name}: f64 = )[^;]+;", rf"\g<1>{float(value)!r};", src, flags=re.M)
        assert n == 1, name
    (ROOT / "src" / "synth.rs").write_text(src)
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target" / "tune"))
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=ROOT, env=env, check=True)
    (ROOT / "src" / "synth.rs").write_text(BASE)
    binary = ROOT / "target" / "tune" / "release" / "jtalk"
    out = SCR / "tune-wav" / hashlib.sha1(key.encode()).hexdigest()[:10]
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for i, line in enumerate(LINES):
        wav = out / f"{i}.wav"
        subprocess.run([str(binary), "speak", line, *FLAGS, "-o", str(wav)], check=True)
        rows.append(score.measure(wav, line, "small.en"))
    result = {
        "ovrl": float(np.mean([r["dnsmos_ovrl"] for r in rows])),
        "sig": float(np.mean([r["dnsmos_sig"] for r in rows])),
        "bak": float(np.mean([r["dnsmos_bak"] for r in rows])),
        "wer": float(np.mean([r["wer"] for r in rows])),
        "prob": float(np.mean([r["word_prob"] for r in rows])),
        "dir": str(out),
    }
    cache[key] = result
    CACHE.write_text(json.dumps(cache, indent=1))
    return result

if __name__ == "__main__":
    consts = json.loads(sys.argv[1]) if len(sys.argv) > 1 else {}
    r = run(consts)
    print(json.dumps(consts), {k: round(v, 3) for k, v in r.items() if k != "dir"})
