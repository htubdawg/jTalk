# Automatic scoring

`tools/score/score.py` renders a fixed test set with two builds and scores
both without a listener. Use it to screen changes before a listening check.
It compares jTalk with itself. No human recording is involved.

| Measure | Tool | What it tells us |
| --- | --- | --- |
| Words heard, word error rate, mean word probability | [Whisper](https://github.com/SYSTRAN/faster-whisper) `small.en` on CPU | Intelligibility. The minimal pairs in a carrier phrase isolate consonants |
| SIG, BAK, OVRL | [DNSMOS P.835](https://github.com/microsoft/DNS-Challenge/tree/master/DNSMOS) | Predicted listener ratings of the voice signal, noise and overall quality |
| Duration, pitch median and range, voiced fraction, 4–8 kHz energy, peak, quiet gaps | librosa / NumPy | Checks timing, intonation, hiss and the broken-up cadence measure used in the [connected speech notes](connected-speech-notes.md) |

DNSMOS was trained on recorded speech, so jTalk sits low on its 1–5 scale.
Read differences between builds, not absolute values. Whisper's language
model can fill in a word it barely heard, so word probability is reported
alongside the error rate.

## Run it

Install the Python packages once (CPU only; about 1 GB with the Whisper
model, which downloads from Hugging Face on first use):

```sh
python3 -m venv .venv-score
.venv-score/bin/pip install -r tools/score/requirements.txt
```

Cloud sessions on the jTalk environment have these preinstalled in
`/opt/jtalk-score` by the environment's setup script; use
`/opt/jtalk-score/bin/python` in place of `.venv-score/bin/python`.

Compare a revision with the working tree, or two revisions:

```sh
.venv-score/bin/python tools/score/score.py compare --baseline claude-branch-one
.venv-score/bin/python tools/score/score.py compare --baseline HEAD~1 --candidate HEAD --group pairs
```

The report goes to `target/score/report/report.md`. Cases whose audio did
not change are marked `same`. A change is marked `worse`, `better` or
`mixed` when the error rate moves, or word probability, OVRL or SIG move by
more than the thresholds at the top of the script. `listen.html` in the same
folder is a self-contained blind A/B page (audio embedded) with only the changed
cases, matched at −23 LUFS. Use `--case` to keep it to a few lines.

Builds and scores are cached under `target/score/`, so repeated comparisons
against the same baseline only render and score the candidate. Cases are
defined in [`tools/score/cases.toml`](../tools/score/cases.toml).
