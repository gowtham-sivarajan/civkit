# CivKit for MATLAB

> **Provenance:** First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 16:55 IST - last edited 2026-12-11 IST.

The `+civkit` package exposes the CivKit calculation registry and read-only DXF analysis to MATLAB. It uses
MATLAB's Python interface with the existing CivKit wheel.

## Set up offline

1. Choose a standard CPython supported by your MATLAB release and the CivKit wheel. CPython 3.13 works with the
   MATLAB Python interface in R2026a and R2026b. Use a wheel that matches the operating system and architecture
   of your Python installation. [MathWorks compatibility table](https://www.mathworks.com/support/requirements/python-compatibility.html).
2. Install the local wheel in that Python environment using `python -m pip install --no-index --no-deps "path-to-civkit.whl"`.
3. In a fresh MATLAB session, point `pyenv` at that interpreter before calling Python. Add the folder that contains
   `+civkit` to the MATLAB path.

```matlab
pyenv(Version="C:\path\to\python.exe", ExecutionMode="OutOfProcess")
addpath(fullfile(pwd, "integrations", "matlab"))  % From the CivKit repository root
civkit.version()
```

On macOS or Linux, pass the full path to the matching `python3` executable to `pyenv`.

## Workbench and add-on

Run `CivKit` after setting up Python. **Calculations** builds its form from the registry and
shows results, warnings, references, and the trace. Enter list values as JSON arrays such as
`[10, 15, 25]` and review the units displayed next to the input. **DXF review** shows drawing
units, measured layer quantities, and findings. Its CSV comes from the same file snapshot.

To build the add-on from the repository root in MATLAB R2026a:

```matlab
addpath(fullfile(pwd, "integrations", "matlab"))
packagePath = buildCivKitToolbox(fullfile(pwd, "dist"));
```

Install `CivKit.mltbx` using MATLAB's local add-on installer. Then select **CivKit** under
**Apps** or run `CivKit`. The toolbox contains the MATLAB workbench and adapter. Configure
your own compatible CPython environment and install the CivKit wheel as described above.
When checking an installed copy, remove the source checkout's MATLAB integration folder
from the MATLAB path so the installed launcher and adapter are used.

## API

| Function | Result |
|---|---|
| `civkit.list()` | Calculation descriptors |
| `civkit.describe(id, version)` | A descriptor for an ID. Omitting `version` selects the latest. |
| `civkit.call(id, inputs, Version=…, OutputUnits=…)` | Calculation result with outputs, trace, assumptions, references, and warnings |
| `civkit.outputTable(result)` | MATLAB table of named outputs with values and units |
| `civkit.analyzeDrawing(path, Detail="layer")` | A report on a local DXF, including quantities and unit findings. Use `Detail="entity"` for per-entity records. |
| `civkit.scheduleCsv(path)` | Quantity schedule as CSV text |
| `civkit.version()` | CivKit engine version |

Use `struct("value", value, "unit", unit)` for quantities. The Python interface also accepts quantity strings
such as `"1.5 m"`, choice strings, and plain numbers for dimensionless inputs. For a list quantity with one
element, assign `quantity.value = {1.5}` so MATLAB encodes the value as a JSON array.

```matlab
inputs = struct("bottom_width", "1.5 m", "side_slope", 2, ...
    "depth", "0.6 m", "manning_n", 0.013, "bed_slope", 0.002);
[result, responseJson] = civkit.call("fluids.open_channel.manning_trapezoidal", inputs);
civkit.outputTable(result)
```

An optional second output from `list`, `describe`, `call`, and `analyzeDrawing` returns the response as JSON
text. Use it when JSON field names, arrays, or null values matter. Engine errors use MATLAB identifiers such
as `civkit:MISSING_UNIT`. Their `civkit:ErrorDetails` cause contains the full JSON error list, including any
input names and zero-based indexes reported by CivKit. `scheduleCsv` returns the CSV for the caller to save.
The adapter prints the engineering disclaimer with calculation and drawing outputs. Because `civkit.list()` reads
descriptors dynamically from the Python engine, reinstalling the rebuilt wheel exposes newer calculations (15 total,
including `cantilever`, `overhanging`, `fixed_ended`, and `continuous` beams) without modifying `+civkit`.

Open [earthwork_and_dxf.m](examples/earthwork_and_dxf.m) in the Live Editor to inspect the C1 earthwork
result and the F3 drawing findings.

## Verification

On 2026-12-03, the adapter passed on Windows x64 with MATLAB R2026a, CPython 3.12.14 in out-of-process mode,
and the CivKit 0.2.0 wheel.

- The registry, descriptors, and 16 calculation and error cases matched the standalone Python API. The cases
  included an explicit output-unit override and errors with multiple inputs or a list-element index.
- Layer and entity reports and CSV text matched Python exactly for F1–F5 and a copy at a path with spaces and
  non-ASCII characters. Each DXF's bytes matched before and after analysis.
- The example ran in MATLAB and displayed its result table and disclaimer. The adapter also loaded from a
  folder with spaces in its path. Python socket connections and DNS lookups were blocked during the checks.

On 2026-12-11, `buildCivKitToolbox` rebuilt `CivKit.mltbx` (version `0.1.0`), installed it into MATLAB R2026a (`Add-Ons/Toolboxes/CivKit`), verified off-repo execution (`rmpath` on `integrations/matlab`), and exercised the live `civkit.workbench()` `uifigure` GUI in `matlab -batch` against `.venv` Python `3.14.10` (`pyenv` OutOfProcess): selecting every one of all 15 calculations (`1/15` through `15/15`), populating all GUI inputs (with JSON array inputs), running `Run calculation` (`uitable` outputs, `Trace`/`Assumptions`/`References`, footer disclaimer), plus DXF `F3` `analyzeDrawing` / `scheduleCsv` checks. Checking with CPython 3.13 (explicitly listed in MathWorks' support table) and clicking the `uigetfile`/`uiputfile` pickers remain manual.

CivKit results support, and do not replace, the judgement of a qualified engineer.
