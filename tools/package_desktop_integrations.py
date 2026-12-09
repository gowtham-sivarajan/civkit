# Provenance: OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), 2026-12-08 IST.
"""Stage CivKit integration packages and write Tauri's resource configuration."""

import argparse
import json
from pathlib import Path
import shutil
import sys
from zipfile import ZipFile

from package_python_editors import OUT as EDITOR_OUT, ROOT, package_vscode, package_xcode, write_file


OUT = ROOT / "dist/desktop-integrations"
CAD_RELEASE = ROOT / "release-candidates/v0.2.0-unverified"


def package_notebooks(destination):
    source = ROOT / "integrations/jupyter"
    fixture = "tests/fixtures/dxf/f3_units_mismatch.dxf"
    with ZipFile(destination, "w") as archive:
        for notebook in sorted(source.glob("*.ipynb")):
            write_file(archive, notebook, notebook.name)
        write_file(archive, source / "README.md", "README.md")
        write_file(archive, ROOT / fixture, fixture)
        write_file(archive, ROOT / "LICENSE", "LICENSE")


def add_matlab_source(archive):
    source = ROOT / "integrations/matlab"
    files = [source / name for name in ("CivKit.m", "gettingStarted.m", "README.md")]
    files += sorted(path for path in (source / "+civkit").rglob("*") if path.suffix in {".m", ".py"})
    for path in files:
        write_file(archive, path, "matlab/" + path.relative_to(source).as_posix())
    write_file(archive, ROOT / "LICENSE", "LICENSE")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wheel", "--windows-wheel", dest="wheel", type=Path, help="CivKit CPython 3.11+ abi3 wheel from maturin")
    parser.add_argument("--mcp", "--windows-mcp", dest="mcp", type=Path, help="CivKit MCP executable from cargo")
    parser.add_argument("--matlab-toolbox", type=Path, help="CivKit.mltbx from buildCivKitToolbox")
    args = parser.parse_args()
    if bool(args.wheel) != bool(args.mcp):
        parser.error("Provide --wheel and --mcp together.")
    if args.wheel and not (
        args.wheel.name.startswith("civkit-")
        and args.wheel.name.endswith(".whl")
    ):
        parser.error("The wheel must be a CivKit Python wheel (.whl).")
    if args.matlab_toolbox and args.matlab_toolbox.suffix != ".mltbx":
        parser.error("--matlab-toolbox must point to a MATLAB toolbox package.")

    resources = {}

    def register(source, destination):
        resources["../../../" + source.relative_to(ROOT).as_posix()] = destination

    def stage(source, destination):
        path = OUT / destination
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, path)
        register(path, destination)

    EDITOR_OUT.mkdir(parents=True, exist_ok=True)
    if sys.platform == "darwin":
        editor = "CivKit-Xcode-source.zip"
        package_xcode()
    else:
        editor = "CivKit-VSCode.vsix"
        package_vscode()
    register(EDITOR_OUT / editor, f"python-editors/{editor}")

    for name in ("jupyter", "matlab"):
        (OUT / name).mkdir(parents=True, exist_ok=True)
    notebooks = "jupyter/CivKit-Jupyter-notebooks.zip"
    package_notebooks(OUT / notebooks)
    register(OUT / notebooks, notebooks)
    matlab_source = "matlab/CivKit-MATLAB-source.zip"
    with ZipFile(OUT / matlab_source, "w") as archive:
        add_matlab_source(archive)
    register(OUT / matlab_source, matlab_source)
    if args.matlab_toolbox:
        stage(args.matlab_toolbox, "matlab/CivKit.mltbx")

    if sys.platform == "win32":
        for host in ("autocad", "civil3d"):
            name = f"civkit-0.2.0-{host}-windows-x64-unverified.zip"
            register(CAD_RELEASE / name, f"cad/{name}")
    if args.wheel:
        stage(args.wheel, f"python/{args.wheel.name}")
        wheel_name = "python/wheel-name.txt"
        (OUT / wheel_name).write_text(args.wheel.name + "\n", encoding="ascii")
        register(OUT / wheel_name, wheel_name)
        mcp_name = "civkit-mcp.exe" if sys.platform == "win32" else "civkit-mcp"
        stage(args.mcp, f"mcp/{mcp_name}")
        offline_name = "CivKit-MATLAB-Windows-x64-offline.zip" if sys.platform == "win32" else "CivKit-MATLAB-offline.zip"
        offline = f"matlab/{offline_name}"
        with ZipFile(OUT / offline, "w") as archive:
            add_matlab_source(archive)
            if args.matlab_toolbox:
                write_file(archive, args.matlab_toolbox, "CivKit.mltbx")
            write_file(archive, args.wheel, args.wheel.name)
        register(OUT / offline, offline)

    config = {"bundle": {"resources": resources}}
    (OUT / "tauri-resources.json").write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8")
    print(OUT / "tauri-resources.json")


if __name__ == "__main__":
    main()
