# Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 23:18 IST.
"""Build the CivKit VSIX and Xcode source ZIP with the Python standard library."""

import json
from pathlib import Path
import sys
from xml.sax.saxutils import escape
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist/python-editors"


def write_bytes(archive, name, data):
    entry = ZipInfo(name)
    entry.external_attr = 0o644 << 16
    archive.writestr(entry, data, compress_type=ZIP_DEFLATED)


def write_file(archive, source, name):
    write_bytes(archive, name, source.read_bytes())


def package_vscode():
    source = ROOT / "integrations/vscode"
    package = json.loads((source / "package.json").read_text(encoding="utf-8"))
    name, version, publisher, title, description, engine = (
        escape(value, {'"': "&quot;"}) for value in (
            package["name"], package["version"], package["publisher"], package["displayName"],
            package["description"], package["engines"]["vscode"],
        )
    )
    manifest = f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
  <Metadata>
    <Identity Language="en-US" Id="{name}" Version="{version}" Publisher="{publisher}"/>
    <DisplayName>{title}</DisplayName>
    <Description xml:space="preserve">{description}</Description>
    <Categories>Other</Categories>
    <Properties><Property Id="Microsoft.VisualStudio.Code.Engine" Value="{engine}"/></Properties>
    <License>extension/LICENSE</License>
  </Metadata>
  <Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.License" Path="extension/LICENSE" Addressable="true"/>
  </Assets>
</PackageManifest>
"""
    content_types = """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="vsixmanifest" ContentType="text/xml"/>
  <Default Extension="json" ContentType="application/json"/>
  <Default Extension="cjs" ContentType="application/javascript"/>
  <Default Extension="js" ContentType="application/javascript"/>
  <Default Extension="css" ContentType="text/css"/>
  <Default Extension="html" ContentType="text/html"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="py" ContentType="text/plain"/>
  <Default Extension="md" ContentType="text/plain"/>
  <Override PartName="/extension/LICENSE" ContentType="text/plain"/>
</Types>
"""
    with ZipFile(OUT / "CivKit-VSCode.vsix", "w") as archive:
        write_bytes(archive, "extension.vsixmanifest", manifest.encode())
        write_bytes(archive, "[Content_Types].xml", content_types.encode())
        for name in ("package.json", "extension.cjs", "engine.py", "README.md",
                     "ui/workbench.html", "ui/workbench.js", "ui/workbench.css"):
            write_file(archive, source / name, f"extension/{name}")
        desktop = ROOT / "apps/desktop"
        write_file(archive, desktop / "src/reference-examples.json", "extension/ui/reference-examples.json")
        write_file(archive, desktop / "public/orb/poster.png", "extension/ui/orb.png")
        write_file(archive, ROOT / "LICENSE", "extension/LICENSE")


def package_xcode():
    source = ROOT / "integrations/xcode"
    with ZipFile(OUT / "CivKit-Xcode-source.zip", "w") as archive:
        for relative in (
            "README.md", "CivKitEditor.xcodeproj/project.pbxproj",
            "CivKitEditor.xcodeproj/xcshareddata/xcschemes/CivKitEditor.xcscheme",
            "CivKitEditor/App.swift", "CivKitEditor/Sandbox.entitlements",
            "CivKitSourceEditor/Info.plist", "CivKitSourceEditor/SourceEditor.swift",
            "CivKitSourceEditor/import_civkit.py", "CivKitSourceEditor/earthwork.py",
            "CivKitSourceEditor/drawing_review.py",
        ):
            write_file(archive, source / relative, f"CivKit-Xcode/{relative}")
        write_file(archive, ROOT / "LICENSE", "CivKit-Xcode/LICENSE")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    package_vscode()
    package_xcode()
    name = "CivKit-Xcode-source.zip" if sys.platform == "darwin" else "CivKit-VSCode.vsix"
    config = {"bundle": {"resources": {f"../../../dist/python-editors/{name}": f"python-editors/{name}"}}}
    (OUT / "tauri-resources.json").write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8")
    print(OUT)
