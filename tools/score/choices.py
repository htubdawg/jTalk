#!/usr/bin/env python3
"""Make a pick-one listening page from several jTalk builds.

Each option renders the same lines, joined into one clip with short pauses
and matched in loudness. Options are shown as A, B, C, … in random order, so
the listener only has to choose the take they like best.

    python tools/score/choices.py --out target/score/choices \\
        --option current=target/score/bin/abc/jtalk \\
        --option warmer=/path/to/jtalk --flags "--breath 0.73" \\
        --line "Where did you find the map?" --line "Stay with me."

The folder gets index.html, audio/A.wav … and key.json, which maps the
letters back to the option names. key.json is not linked from the page.
"""

from __future__ import annotations

import argparse
import html
import json
import random
import shlex
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import pyloudnorm
import soundfile

RATE = 48_000
LUFS = -23.0
PAUSE = 0.7


def render_option(binary: str, lines: list[str], flags: list[str]) -> np.ndarray:
    pieces = []
    with tempfile.TemporaryDirectory() as folder:
        for index, line in enumerate(lines):
            path = Path(folder) / f"{index}.wav"
            subprocess.run(
                [binary, "speak", line, *flags, "--sample-rate", str(RATE), "-o", str(path)],
                check=True,
                capture_output=True,
            )
            audio, _ = soundfile.read(path, dtype="float64")
            pieces += [audio, np.zeros(int(PAUSE * RATE))]
    joined = np.concatenate(pieces)
    loudness = pyloudnorm.Meter(RATE).integrated_loudness(joined)
    return np.clip(joined * 10 ** ((LUFS - loudness) / 20), -1, 1)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True)
    parser.add_argument("--option", action="append", required=True, help="NAME=PATH to a jtalk binary")
    parser.add_argument("--line", action="append", required=True)
    parser.add_argument("--flags", default="", help="extra jtalk speak flags for every option")
    parser.add_argument("--title", default="Pick a voice")
    parser.add_argument("--seed", type=int, default=0)
    args = parser.parse_args()

    options = [tuple(o.split("=", 1)) for o in args.option]
    random.Random(args.seed).shuffle(options)
    out = Path(args.out)
    (out / "audio").mkdir(parents=True, exist_ok=True)
    key = {}
    for letter, (name, binary) in zip("ABCDEFGH", options):
        audio = render_option(binary, args.line, shlex.split(args.flags))
        soundfile.write(out / "audio" / f"{letter}.wav", audio, RATE, subtype="PCM_16")
        key[letter] = name
    (out / "key.json").write_text(json.dumps(key, indent=1))

    letters = list(key)
    lines = "".join(f"<li>{html.escape(line)}</li>" for line in args.line)
    cards = "".join(
        f'<section><h2>{letter}</h2><audio controls preload="none" src="audio/{letter}.wav"></audio>'
        f'<button type="button" data-pick="{letter}">Pick {letter}</button></section>'
        for letter in letters
    )
    page = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{html.escape(args.title)}</title>
<meta name="claude:search" content="A pick-one listening page for a speech synthesizer. Several versions read the same short lines; the listener plays each and picks the one they like best. Simple cards with an audio player and a pick button.">
<link href="https://fonts.googleapis.com/css2?family=Red+Hat+Display:wght@700&family=Red+Hat+Text:wght@400;600&display=swap" rel="stylesheet">
<style>
:root{{color-scheme:light dark;--bg:light-dark(#fff,#070f26);--ink:light-dark(#0b1f4b,#e8ecf6);--line:light-dark(#d7dce8,#24315a);--acc:#e0115f}}
:root[data-theme=light]{{color-scheme:light}}:root[data-theme=dark]{{color-scheme:dark}}
*{{box-sizing:border-box;min-width:0}}
body{{margin:0;background:var(--bg);color:var(--ink);font:16px/1.55 "Red Hat Text",system-ui,sans-serif}}
header{{background:#0b1f4b;color:#fff;padding:28px 16px 22px}}
header div,main{{max-width:760px;margin:0 auto}}
h1{{font:700 clamp(30px,6vw,44px)/1.05 "Red Hat Display",system-ui,sans-serif;margin:0 0 10px}}
header p,header ol{{margin:6px 0 0;opacity:.92}}
main{{padding:12px 16px 48px;display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,320px),1fr));gap:14px}}
section{{border:1px solid var(--line);border-radius:12px;padding:14px;display:grid;gap:10px}}
section.picked{{border-color:var(--acc);box-shadow:inset 0 0 0 2px var(--acc)}}
h2{{font:700 28px "Red Hat Display",sans-serif;margin:0}}
audio{{width:100%;height:44px}}
button{{font:600 16px "Red Hat Text",sans-serif;min-height:44px;border-radius:8px;border:0;background:var(--acc);color:#fff;cursor:pointer}}
button:focus-visible{{outline:3px solid var(--acc);outline-offset:2px}}
#choice{{grid-column:1/-1;font-weight:600;margin:4px 0 0}}
</style></head><body>
<header><div><h1>{html.escape(args.title)}</h1>
<p>Each option reads the same lines. Play them and pick the one you like best.</p>
<ol>{lines}</ol></div></header>
<main>{cards}<p id="choice" aria-live="polite"></p></main>
<script>
{{
for (const b of document.querySelectorAll('[data-pick]')) b.addEventListener('click', () => {{
  for (const s of document.querySelectorAll('section')) s.classList.toggle('picked', s.contains(b));
  document.getElementById('choice').textContent = `You picked ${{b.dataset.pick}}. Tell Claude "${{b.dataset.pick}}".`;
}});
}}
</script></body></html>
"""
    (out / "index.html").write_text(page)
    print(out / "index.html")


if __name__ == "__main__":
    main()
