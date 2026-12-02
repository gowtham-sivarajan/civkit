#!/usr/bin/env python3
# Provenance: last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 00:41 IST.
"""Package the two Windows CAD plugin builds and write SHA-256 checksums."""

import argparse
import hashlib
from pathlib import Path
from tempfile import TemporaryDirectory
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parents[1]
AUTOCAD = ROOT / "integrations" / "autocad"
CIVIL3D = ROOT / "integrations" / "civil3d"
BUILD_OUTPUT = Path("bin") / "Release" / "net10.0-windows"
NATIVE_DLL = "civkit_ffi.dll"


def package(output: Path, autocad: Path, civil3d: Path) -> None:
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    native = (autocad / NATIVE_DLL).read_bytes()
    if not native or native != (civil3d / NATIVE_DLL).read_bytes():
        raise ValueError("Both CAD plugin builds must contain the same nonempty CivKit native DLL.")
    if output.exists():
        raise FileExistsError(f"Choose a new output directory. Already exists: {output}")

    builds = [("autocad", autocad / "CivKit.AutoCAD.dll"), ("civil3d", civil3d / "CivKit.Civil3D.dll")]
    output.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix=".civkit-cad-", dir=output.parent) as temporary:
        staging = Path(temporary) / "packages"
        staging.mkdir()
        checksums = []
        for product, managed in builds:
            if not managed.is_file() or managed.stat().st_size == 0:
                raise ValueError(f"Missing or empty managed plugin: {managed}")
            path = staging / f"civkit-{version}-{product}-windows-x64.zip"
            with ZipFile(path, "w", compression=ZIP_DEFLATED) as archive:
                archive.write(managed, managed.name)
                archive.writestr(NATIVE_DLL, native)
                archive.write(ROOT / "LICENSE", "LICENSE")
                archive.write(AUTOCAD / "README.md", "README.md")
            checksum = hashlib.sha256(path.read_bytes()).hexdigest()
            checksums.append(f"{checksum}  {path.name}")

        (staging / "SHA256SUMS.txt").write_text("\n".join(checksums) + "\n", encoding="ascii", newline="\n")
        staging.rename(output)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New directory for the ZIP archives and SHA256SUMS.txt")
    parser.add_argument("--autocad-dir", type=Path, default=AUTOCAD / BUILD_OUTPUT)
    parser.add_argument("--civil3d-dir", type=Path, default=CIVIL3D / BUILD_OUTPUT)
    args = parser.parse_args()
    try:
        package(args.output.resolve(), args.autocad_dir, args.civil3d_dir)
    except (OSError, ValueError) as error:
        parser.exit(1, f"{parser.prog}: {error}\n")
    print(f"Wrote CAD plugin archives and SHA256SUMS.txt under {args.output}")


if __name__ == "__main__":
    main()
