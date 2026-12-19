"""Export every wildlife sound for jSword as OGG, with its manifest.

    python export.py OUT_DIR [--variants 8] [--keep-wav]

Runs `jtalk call --export-all` into OUT_DIR, converts each WAV to OGG
Vorbis with ffmpeg (jSword's audio is OGG) and rewrites manifest.json to
name the OGG files. Files are `kind/clip_sound_NN.ogg`.
"""

import argparse
import json
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("out", type=pathlib.Path)
    parser.add_argument("--variants", type=int, default=8)
    parser.add_argument("--quality", default="6", help="Vorbis quality, 0-10")
    parser.add_argument("--keep-wav", action="store_true")
    args = parser.parse_args()
    if shutil.which("ffmpeg") is None:
        sys.exit("ffmpeg is needed to write OGG")

    subprocess.run(
        ["cargo", "run", "--release", "--quiet", "--", "call", "--export-all",
         "--variants", str(args.variants), "-o", str(args.out)],
        cwd=ROOT,
        check=True,
    )
    manifest_path = args.out / "manifest.json"
    manifest = json.loads(manifest_path.read_text())
    for entry in manifest["files"]:
        wav = args.out / entry["file"]
        ogg = wav.with_suffix(".ogg")
        subprocess.run(
            ["ffmpeg", "-loglevel", "error", "-y", "-i", str(wav),
             "-c:a", "libvorbis", "-q:a", args.quality, str(ogg)],
            check=True,
        )
        if not args.keep_wav:
            wav.unlink()
        entry["file"] = str(pathlib.Path(entry["file"]).with_suffix(".ogg"))
    manifest_path.write_text(json.dumps(manifest, indent=1))
    print(f"{len(manifest['files'])} files in {args.out}")


if __name__ == "__main__":
    main()
