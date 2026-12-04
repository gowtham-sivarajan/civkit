# CivKit Python for VS Code

> **Provenance:** last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 16:53 IST.

Install the extension with **Extensions → … → Install from VSIX…** and choose
`CivKit-VSCode.vsix`. Install the CivKit wheel into a local Python environment.
The extension works offline and uses the same CivKit Python API as scripts.

The Windows and Linux [desktop alpha installers](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md) include the VSIX.
In CivKit Desktop, open **Apps → Python → VS Code setup & install** to save a copy.

1. Run **CivKit: Select Python Interpreter** and choose the executable from
   that environment (`Scripts/python.exe` on Windows or `bin/python` on Linux).
2. Run **CivKit: Open Workbench**. The Earthwork worksheet starts with the
   reference calculation that produces a total cut of 4,900 m³.
3. Edit the JSON and click **Calculate**. Expand **Calculation record** for the
   trace, references, assumptions, and warnings.

You can also select a CivKit JSON request in the editor and run **CivKit:
Calculate Selected JSON**. It opens a separate Markdown result with the full
record and leaves the source document intact. The interpreter is saved in
VS Code's extension state and must be chosen locally.

The VSIX installation and calculation command handlers passed on Windows. A live walkthrough of the VS Code
workbench remains pending.
