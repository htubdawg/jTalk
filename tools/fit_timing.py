#!/usr/bin/env python3
"""Fit jTalk's log-duration coefficients from LibriTTSLabel TextGrids."""

import argparse
from bisect import bisect_right
from collections import Counter
from pathlib import Path
import re
import tarfile

import numpy as np


ROOT = Path(__file__).resolve().parents[1]
ENGLISH = (ROOT / "src/english.rs").read_text()
VOWELS = set(re.findall(r'"([A-Z]+)"', ENGLISH.split("const VOWELS:", 1)[1].split("];", 1)[0]))
FUNCTION_WORDS = set(
    re.findall(r'"([a-z]+)"', ENGLISH.split("const FUNCTION_WORDS:", 1)[1].split("];", 1)[0])
)
VOICED = {"B", "D", "G", "V", "DH", "Z", "ZH", "JH"}
VOICELESS = {"P", "T", "K", "F", "TH", "S", "SH", "CH", "HH"}
SONORANTS = {"L", "M", "N", "NG", "R", "W", "Y"}
PHONES = VOWELS | VOICED | VOICELESS | SONORANTS
FEATURES = (
    "primary stress", "secondary stress", "function word", "word initial", "word final",
    "phrase-final nucleus", "phrase-final coda", "vowel before voiced obstruent",
    "vowel before voiceless obstruent", "consonant cluster",
)
INTERVAL = re.compile(
    r'intervals \[\d+\]:\s*xmin = (\S+)\s*xmax = (\S+)\s*text = "([^"\n]*)"'
)


def parse_grid(text):
    def intervals(tier):
        return [
            (float(start), float(end), label)
            for start, end, label in INTERVAL.findall(tier)
        ]

    match = re.search(r'name = "words"(.*)name = "phones"(.*)', text, re.S)
    if match is None:
        return []
    words = [entry for entry in intervals(match[1]) if entry[2]]
    starts = [entry[0] for entry in words]
    word_phones = [[] for _ in words]
    for start, end, label in intervals(match[2]):
        if label.lower() in {"", "sil", "sp"}:
            continue
        stress = int(label[-1]) if label[-1].isdigit() else 0
        phone = label.rstrip("012")
        if stress == 0:
            phone = {"AH": "AX", "IH": "IX"}.get(phone, phone)
        word_index = bisect_right(starts, (start + end) / 2) - 1
        if phone not in PHONES or word_index < 0 or (start + end) / 2 >= words[word_index][1]:
            return []
        if not 0.009 <= end - start <= 0.6:
            return []
        word_phones[word_index].append((phone, stress, end - start))
    if any(not phones for phones in word_phones):
        return []

    rows = []
    for i, ((start, end, word), phones) in enumerate(zip(words, word_phones)):
        first_word = i == 0 or start - words[i - 1][1] >= 0.08 - 1e-6
        final_word = i + 1 == len(words) or words[i + 1][0] - end >= 0.08 - 1e-6
        function = word in FUNCTION_WORDS and not (first_word and final_word)
        final_nucleus = (
            max((j for j, (phone, _, _) in enumerate(phones) if phone in VOWELS), default=None)
            if final_word else None
        )
        for j, (phone, stress, duration) in enumerate(phones):
            prev = phones[j - 1][0] if j else None
            following = phones[j + 1][0] if j + 1 < len(phones) else None
            vowel = phone in VOWELS
            final_coda = final_nucleus is not None and final_nucleus < j
            features = (
                vowel and stress == 1, vowel and stress == 2, function,
                prev is None, following is None, j == final_nucleus, final_coda,
                vowel and following in VOICED, vowel and following in VOICELESS,
                not vowel and bool({prev, following} & (PHONES - VOWELS)),
            )
            legacy = legacy_weight(phone, stress) * (0.85 if function else 1)
            legacy *= 1.35 if j == final_nucleus else 1.2 if final_coda else 1
            rows.append((phone, features, duration, legacy))
    return rows


def legacy_weight(phone, stress):
    if phone in {"AW", "AY", "EY", "OW", "OY", "IA", "EA", "UA"}:
        return 0.145
    if phone in {"AX", "IX", "EL", "EM", "EN"}:
        return 0.075
    if phone in VOWELS:
        return 0.125 if stress else 0.086
    if phone in {"P", "B", "T", "D", "K", "G"}:
        return 0.057
    return 0.076 if phone in {"S", "SH", "Z", "CH", "JH"} else 0.055


def load_rows(archive):
    rows = {"train": [], "held-out": []}
    speakers = Counter()
    with tarfile.open(archive, "r|gz") as grids:
        for member in grids:
            parts = Path(member.name).parts
            if len(parts) >= 2 and parts[1] != "train-clean-100":
                break
            if len(parts) != 5 or not member.name.endswith(".TextGrid"):
                continue
            speaker = int(parts[2])
            if speakers[speaker] >= 32:
                continue
            with grids.extractfile(member) as grid:
                utterance = parse_grid(grid.read().decode("utf-8"))
            if utterance:
                key = "held-out" if speaker % 8 == 0 else "train"
                rows[key].extend(utterance)
                speakers[speaker] += 1
    return rows, speakers


def design(rows, inventory):
    ids = {phone: i for i, phone in enumerate(inventory)}
    columns = len(inventory)
    x = np.zeros((len(rows), columns + len(FEATURES)))
    y = np.empty(len(rows))
    legacy = np.empty(len(rows))
    known = np.zeros(len(rows), dtype=bool)
    for i, (phone, features, actual, original) in enumerate(rows):
        if phone in ids:
            x[i, ids[phone]] = 1
            x[i, columns:] = features
            known[i] = True
        y[i] = actual
        legacy[i] = original
    return x, y, legacy, known


def fit(archive, output):
    rows, speakers = load_rows(archive)
    counts = Counter(phone for phone, *_ in rows["train"])
    inventory = sorted(phone for phone, count in counts.items() if count >= 80)
    x, y, legacy, known = design(rows["train"], inventory)
    prior = np.array([np.log(legacy_weight(phone, 0)) for phone in inventory] + [0] * len(FEATURES))
    ridge = np.array([16] * len(inventory) + [100] * len(FEATURES))
    train = x[known]
    coeff = np.linalg.solve(train.T @ train + np.diag(ridge), train.T @ np.log(y[known]) + ridge * prior)
    matched_rate = np.exp(np.mean(np.log(y / legacy)))
    x, y, legacy, known = design(rows["held-out"], inventory)
    contextual = np.where(known, np.clip(np.exp(x @ coeff), 0.012, 0.260), legacy)
    print(f"Train: {sum(s % 8 != 0 for s in speakers)} speakers, {sum(n for s, n in speakers.items() if s % 8 != 0)} utterances, {len(rows['train'])} phones")
    print(f"Held-out: {sum(s % 8 == 0 for s in speakers)} speakers, {sum(n for s, n in speakers.items() if s % 8 == 0)} utterances, {len(y)} phones")
    print(f"Legacy duration multiplier from training data: {matched_rate:.4f}")
    for name, prediction in [("legacy", legacy), ("rate-matched legacy", legacy * matched_rate), ("contextual", contextual)]:
        mae = 1000 * np.mean(np.abs(y - prediction))
        log_rmse = np.sqrt(np.mean((np.log(y) - np.log(prediction)) ** 2))
        print(f"{name}: {mae:.2f} ms phone MAE, {log_rmse:.4f} log-duration RMSE")
    source = "// Generated by tools/fit_timing.py. See docs/contextual-timing.md.\n"
    source += "pub(super) fn log_baseline(phone: &str) -> Option<f64> {\n    Some(match phone {\n"
    source += "".join(f'        "{phone}" => {value:.9f},\n' for phone, value in zip(inventory, coeff))
    source += "        _ => return None,\n    })\n}\n\n"
    source += f"pub(super) const LOG_ADJUSTMENTS: [f64; {len(FEATURES)}] = [\n"
    for name, value in zip(FEATURES, coeff[len(inventory):]):
        number = f"{value:.9f},"
        source += f"    {number:<13} // {name}\n"
    source += "];\n"
    output.write_text(source)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    fit(args.archive, args.output)
