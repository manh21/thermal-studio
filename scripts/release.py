"""Small, dependency-free helpers shared by local packaging and GitHub Actions."""
import argparse
import json
from pathlib import Path
import re
import subprocess
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]


def version():
    raw = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"],
        cwd=ROOT,
    )
    package = next(p for p in json.loads(raw)["packages"] if p["name"] == "thermal-studio")
    value = package["version"]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", value):
        raise SystemExit("Expected a stable Cargo version X.Y.Z")
    return value


def windows(binary):
    # Only package explicitly listed files. dist/ may contain personal documents.
    output = ROOT / "dist/Thermal-Studio-Windows-x64.zip"
    output.parent.mkdir(exist_ok=True)
    with binary.open("rb") as exe:
        if exe.read(2) != b"MZ":
            raise SystemExit("Missing Windows executable")
        exe.seek(60)
        exe.seek(int.from_bytes(exe.read(4), "little"))
        if exe.read(6) != b"PE\0\0\x64\x86":
            raise SystemExit("Expected x64 PE executable")
    with ZipFile(output, "w", ZIP_DEFLATED) as archive:
        archive.write(binary, "Thermal-Studio.exe")
        archive.write(ROOT / "LICENSE", "LICENSE.txt")
        archive.write(ROOT / "rune/LICENSE", "Rune-LICENSE.txt")
        archive.write(ROOT / "rune/THIRD_PARTY_NOTICES.md", "Rune-THIRD_PARTY_NOTICES.md")
    print(output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check-tag")
    parser.add_argument("--windows", type=Path)
    args = parser.parse_args()
    current = version()
    if args.check_tag is not None and args.check_tag != f"v{current}":
        parser.error(f"Tag must match Cargo.toml: v{current}")
    if args.windows:
        windows(args.windows)
    else:
        print(current)
