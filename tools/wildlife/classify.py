"""Screen renders with an AudioSet sound classifier (plan section 7).

For each directory, counts how often any of the intended AudioSet classes is
among the classifier's top 3 for a file, so renders can be compared with
recordings of the same animal:

    python classify.py --want "Bark;Dog" REF_DIR RENDER_DIR

Uses the Audio Spectrogram Transformer fine-tuned on AudioSet
(MIT/ast-finetuned-audioset-10-10-0.4593), on the CPU.
"""

import argparse
import pathlib

import numpy as np
import soundfile as sf
import librosa
import torch
from transformers import ASTFeatureExtractor, ASTForAudioClassification

MODEL = "MIT/ast-finetuned-audioset-10-10-0.4593"


def load(path):
    audio, rate = sf.read(path, always_2d=True)
    audio = audio.mean(axis=1)
    if rate != 16000:
        audio = librosa.resample(audio, orig_sr=rate, target_sr=16000)
    return audio.astype(np.float32)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("dirs", nargs="+")
    parser.add_argument("--want", required=True, help="AudioSet class names separated by ; (names may contain commas)")
    parser.add_argument("--top", type=int, default=3)
    parser.add_argument("--limit", type=int, default=40, help="files per directory")
    parser.add_argument("--show", action="store_true", help="print each file's top classes")
    args = parser.parse_args()
    want = {w.strip() for w in args.want.split(";")}

    extractor = ASTFeatureExtractor.from_pretrained(MODEL)
    model = ASTForAudioClassification.from_pretrained(MODEL).eval()
    labels = model.config.id2label
    unknown = want - set(labels.values())
    if unknown:
        raise SystemExit(f"not AudioSet classes: {sorted(unknown)}")
    torch.set_num_threads(4)

    for directory in args.dirs:
        files = sorted(
            p
            for p in pathlib.Path(directory).rglob("*")
            if p.suffix.lower() in {".wav", ".aif", ".aiff", ".flac", ".ogg"}
        )[: args.limit]
        hits = 0
        tally = {}
        for path in files:
            audio = load(path)[: 16000 * 10]
            inputs = extractor(audio, sampling_rate=16000, return_tensors="pt")
            with torch.no_grad():
                logits = model(**inputs).logits[0]
            top = [labels[int(i)] for i in torch.topk(logits, args.top).indices]
            for label in top:
                tally[label] = tally.get(label, 0) + 1
            hit = bool(want & set(top))
            hits += hit
            if args.show:
                print(f"  {'+' if hit else '-'} {path.name}: {', '.join(top)}")
        common = ", ".join(f"{k} {v}" for k, v in sorted(tally.items(), key=lambda kv: -kv[1])[:6])
        print(f"{directory}: {hits}/{len(files)} with {sorted(want)} in top {args.top}  | most common: {common}")


if __name__ == "__main__":
    main()
