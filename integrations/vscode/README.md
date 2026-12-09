# CivKit Python for VS Code

> **Provenance:** First edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 23:28 IST — last edited 2026-12-09 18:06 IST by Google Gemini (runtime model ID unavailable).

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

Open **Apps → Python → Preview VS Code** in CivKit Desktop to see a read-only Earthwork worksheet.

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

On 2026-12-09, `ui/workbench.js` was updated to cover all 15 registered calculation titles (including
`cantilever`, `overhanging`, `fixed_ended`, and `continuous` beams), the `spans` group title, and missing domain
units (`m^3`, `m/s`, `m^2/s`, `m^3/s`, `N*m`). Repackaging `CivKit-VSCode.vsix` via `tools/package_python_editors.py`
and re-verifying the updated Workbench inside live VS Code with the rebuilt 15-calculation Python wheel remain open.
