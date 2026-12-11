# CivKit Python for VS Code

> **Provenance:** First edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 23:28 IST — last edited 2026-12-11 IST.

Install the extension with **Extensions → … → Install from VSIX…** and choose
`CivKit-VSCode.vsix`. Install the CivKit wheel into a local Python environment.
The extension works offline and uses the same CivKit Python API as scripts.

The Windows and Linux [desktop alpha installers](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md) include the VSIX.
In CivKit Desktop, open **Apps → Python → VS Code setup & install** to save a copy.

1. Run **CivKit: Select Python Interpreter** and choose the executable from
   that environment (`Scripts/python.exe` on Windows or `bin/python` on Linux).
2. Run **CivKit: Open Workbench**. The Earthwork worksheet starts with the
   reference calculation that produces a total cut of 4,900 m³.
3. Enter values in the worksheet and choose units next to the inputs. Use **Load example** for a worked
   starting point. For grouped inputs, use **Paste rows** to replace the table with tab- or comma-separated
   rows in the displayed column order.
4. Click **Calculate** to see quantities and units. Expand **Calculation steps and assumptions** for the
   detailed tables, steps, and references. Warnings appear with the results.
5. Use **Copy value** to choose an output and copy its value with its unit. **Open Markdown summary**
   creates an untitled report beside the Workbench. **Developer details** shows request and response JSON
   and can open an untitled Python script that reproduces the run. Editing the inputs marks the previous
   result stale and disables its handoff actions until recalculation.

Open **Apps → Python → Preview VS Code** in CivKit Desktop to inspect a read-only preview across the catalog.

You can also select a CivKit JSON request in the editor and run **CivKit:
Calculate Selected JSON**. It opens a separate Markdown result with the full
record and leaves the source document intact. The interpreter is saved in
VS Code's extension state and must be chosen locally.

## Initial extension verification

On 2026-12-04, VS Code 1.149.0 on Windows x64 ran the initial VSIX with the JSON worksheet. The interpreter
picker connected to CPython 3.14.10 with the CivKit 0.2.0 wheel. The default Earthwork request returned
4,900 m³ total cut. Editing the first cut area from 40 to 52 m² marked the previous result stale and
recalculating returned 5,200 m³. The expanded calculation record showed the trace, references, assumptions,
and warnings field. Duplicate chainages displayed `OUT_OF_DOMAIN` and cleared the previous result.
**Calculate Selected JSON** opened the 5,200 m³ result with the engineering disclaimer as a separate Markdown
document beside the unchanged source.

On 2026-12-11, `dist/python-editors/CivKit-VSCode.vsix` (`0.1.1`) was rebuilt after `P0-1`/`P1-1`/`P1-2`, installed locally into VS Code (`civkit.civkit-python@0.1.1`), and checked as follows:

- Real VS Code Electron Extension Host (`Code.exe --extensionTestsPath`) activated `civkit.civkit-python@0.1.1`, confirmed all three registered commands, opened the Workbench Webview (`civkit.workbench`), and verified `civkit.calculateSelection` error handling cleanly without a saved interpreter.
- The packaged VSIX's `engine.py` executed all 15 built-in calculations and all 33 scenarios from its bundled `reference-examples.json` against the `.venv` `0.2.0` wheel (`python -I -X utf8`).
- Headless Chromium (`msedge.exe` CDP) drove the packaged VSIX's `ui/workbench.html` + `ui/workbench.js` connected to `engine.py` across all 15 built-in calculations (`Load example`, `Calculate`, scalar/table/trace outputs, disclaimers, Markdown and Python handoff messages, edit-induced `Inputs changed · recalculate` stale state with disabled handoff controls, `Paste rows`, and `OUT_OF_DOMAIN` error handling).
- Interactive clicking of the native OS `Select Python` file picker inside a live VS Code window remains manual.
