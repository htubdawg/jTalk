import os as _os
RESEARCH = _os.environ.get("JTALK_RESEARCH", str(__import__("pathlib").Path(__file__).resolve().parents[3] / "target" / "research"))
"""Nasal checks on "My mom made noodles on Monday morning. Let me know when you are ready."

    nasal.py TAG=WAV ...          (the reference, ref/line8.wav, is printed first)
    nasal.py --tune '{"CONST": v}' ...   (render with tune.py, use its line 8)

Prints, per take:
  * murmur minus the following vowel, in dB, for bands 0-0.4k, 0.4-1.2k,
    1.2-2.5k, 2.5-5k (jTalk phone times come from the dump helper; the
    reference uses its own phoneme alignments);
  * forced-choice identification of the 14 nasal slots among sonorants and
    B/D (m n ŋ l ɹ w j b d), with the label heard for each slot.
Needs the dump helper built: (cd tools/score/research/dump &&
CARGO_TARGET_DIR=../../../../target/dumpbuild cargo build --release).
Set HF_HUB_OFFLINE=1 once the phoneme model is cached (Hugging Face rate limits).
"""
import sys, json, subprocess, warnings
from pathlib import Path
warnings.filterwarnings("ignore")
import numpy as np, soundfile as sf, librosa
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools" / "score")); sys.path.insert(0, str(Path(__file__).parent))
import score
score.CONSONANT_CLASSES = [["m", "n", "ŋ", "l", "ɹ", "w", "j", "b", "d"]]
TEXT = "My mom made noodles on Monday morning. Let me know when you are ready."
IPA = "{m} aɪ {m} ɑː {m} {m} eɪ d {n} uː d ə l z ɑː {n} {m} ʌ {n} d eɪ {m} ɔ ɹ {n} ɪ {ŋ} l ɛ t {m} iː {n} oʊ w ɛ {n} j uː ɑː ɹ ɹ ɛ d i"
SLOTS = "my mom1 mom2 made noodles on Monday1 Monday2 morning1 morning2 morning3 me know when".split()
BANDS = [(0, 400), (400, 1200), (1200, 2500), (2500, 5000)]
VOWELS = set("AA AE AH AO AW AY EH ER EY IH IX IY OW OY UH UW AX".split())
DUMP = ROOT / "target" / "dumpbuild" / "release" / "dump"

def bands(y, sr, a, b):
    seg = y[int(a * sr):int(b * sr)]
    S = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2; f = np.fft.rfftfreq(len(seg), 1 / sr)
    return np.array([10 * np.log10(S[(f >= lo) & (f < hi)].sum() + 1e-12) for lo, hi in BANDS])

def murmur(y, sr, phones, nasal, vowel):
    d = []
    for (p, a, b), (q, c, e) in zip(phones, phones[1:]):
        if p in nasal and vowel(q):
            d.append(bands(y, sr, a + 0.25 * (b - a), b - 0.25 * (b - a)) - bands(y, sr, c + 0.25 * (e - c), e - 0.25 * (e - c)))
    return np.mean(d, 0)

def jtalk_phones():
    out = subprocess.run([str(DUMP), TEXT, "legacy"], capture_output=True, text=True, check=True).stdout
    return [(p, float(a), float(b)) for a, b, p in (l.split() for l in out.splitlines())]

def reference_phones():
    from piper_tts import PiperVoice
    v = PiperVoice.load(f"{RESEARCH}/ref/en_US-lessac-medium.onnx", include_alignments=True)
    toks, audio, t = [], [], 0.0
    for ch in v.synthesize(TEXT, include_alignments=True):
        sr = ch.sample_rate; audio.append(ch.audio_float_array)
        for al in ch.phoneme_alignments:
            d = int(al.num_samples) / sr; toks.append((al.phoneme, t, t + d)); t += d
    return np.concatenate(audio), sr, [x for x in toks if x[0] not in "ˈˌː "]

def show(tag, y, sr, levels):
    r = score.identify_consonants(librosa.resample(y, orig_sr=sr, target_sr=16000), IPA)["consonants"]
    ok = sum(c["heard"] == c["expected"] for c in r)
    print(f"{tag:<12} murmur-vowel " + " ".join(f"{x:+6.1f}" for x in levels) + f" | nasals {ok}/{len(r)}: "
          + " ".join(f"{s}:{c['heard']}" + ("" if c["heard"] == c["expected"] else "✗") for s, c in zip(SLOTS, r)), flush=True)

if __name__ == "__main__":
    y, sr, ph = reference_phones()
    show("reference", y, sr, murmur(y, sr, ph, {"m", "n"}, lambda q: q in set("aɑæʌɔeɛɪiouʊəɐᵻ")))
    jt = jtalk_phones()
    args = sys.argv[1:]
    if args and args[0] == "--tune":
        import tune
        args = [f"{a}={tune.run(json.loads(a))['dir']}/8.wav" for a in args[1:]]
    for arg in args:
        tag, path = arg.rsplit("=", 1)
        y, sr = sf.read(path)
        show(tag[:12], y, sr, murmur(y, sr, jt, {"M", "N"}, lambda q: q in VOWELS))
