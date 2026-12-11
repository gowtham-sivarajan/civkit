# CivKit for AutoCAD and Civil 3D 2027

> **Provenance:** First edited by OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`), 2026-12-07 — last edited 2026-12-11 IST.

CivKit measures the active drawing, checks its units, and exports the engine's drawing report or quantity schedule. The
commands are read-only with respect to the drawing. Unsaved geometry is included. The release target is 64-bit Windows,
AutoCAD 2027 and Civil 3D 2027.

CivKit 0.2.0 is released. The Windows x64 plugin ZIPs are explicitly unverified in Autodesk hosts: AutoCAD 2027 and
Civil 3D 2027 in-host verification is deferred to a later CAD release. The packages passed Rust FFI parity, managed
interop smoke, build, and package-integrity checks only. See the
[release notes and downloads](../../docs/RELEASE_NOTES_v0.2.0.md) and the
[still-open host checklist](#in-host-acceptance-checklist).

## Load a Windows release build

Extract the ZIP for your product. Keep `civkit_ffi.dll` beside the managed DLL in a location trusted by the host.
Run `NETLOAD` and select `CivKit.AutoCAD.dll` in AutoCAD or `CivKit.Civil3D.dll` in Civil 3D. Load one plugin per
session because both register the same command names.

## Build from source

Use the .NET 10 **SDK**, Rust and the x64 MSVC build tools with a Windows SDK. Use the managed assemblies installed with
AutoCAD 2027 or the corresponding ObjectARX SDK. Build from the repository root in PowerShell.

```powershell
cargo build --locked --release -p civkit-ffi
dotnet build integrations/autocad/CivKit.AutoCAD.csproj -c Release -p:RequireCivKitNative=true
dotnet build integrations/civil3d/CivKit.Civil3D.csproj -c Release -p:RequireCivKitNative=true
```

Set `-p:CadManagedDir="C:\path\to\managed-assemblies"` if the Autodesk assemblies are in a different directory. If using a
custom Cargo target directory or an explicit Rust target, set `-p:CivKitNativePath="C:\path\to\civkit_ffi.dll"` to the
matching release DLL.

The DLLs are in `bin/Release/net10.0-windows/` under each project. To stage both release ZIPs and their SHA-256
checksums, run `python tools/package_cad.py target/cad-release` with Python 3.11 or later. Use a new output directory
for each build. Use `--autocad-dir` and `--civil3d-dir` if the two builds use custom output directories.

## Commands

| Command | Result |
|---|---|
| `CIVKITANALYZE` | Shows the units, report warnings and model-space plan quantities in the command window. Preview lists show up to 20 entries each. |
| `CIVKITREPORT` | Prompts for a new file and writes the Rust engine's JSON drawing report. |
| `CIVKITSCHEDULE` | Prompts for a new file and writes the Rust engine's CSV quantity schedule. |

The plugin exports the active database to an ASCII DXF snapshot using Autodesk's `Database.DxfOut`, then the
Rust engine translates that DXF into CivKit's drawing model. The snapshot is written under
`%LOCALAPPDATA%\CivKit\CadSnapshots` and removed after reading. If the host is interrupted during export or file
cleanup fails, an operation directory may remain there. The DXF compatibility and analysis limits are the same as for
the standalone DXF interface. The engine treats paper space separately and reports unsupported drawing content.
Civil 3D uses the shared AutoCAD commands. Civil-specific surfaces, alignments and corridors have no dedicated
analysis in this release.

CivKit results support, and do not replace, the judgement of a qualified engineer.

## Checks without Autodesk access

With the Windows build tools and .NET SDK installed, run these commands from the repository root. They require no
Autodesk installation or licence. The stable Windows job in GitHub CI runs the same managed smoke test.

```powershell
cargo test --locked -p civkit-ffi
cargo build --locked --release -p civkit-ffi
dotnet run --configuration Release --project tests/interop/cad/CivKit.CadSmoke.csproj
```

The Rust tests compare the FFI's reports and schedules with the engine's exact output on F1 through F5. The managed
smoke test calls the same C# interop code used by both plugins and checks the ABI handshake, disclaimer, error response,
and selected JSON and CSV results on those fixtures.

## In-host acceptance checklist — deferred to a later CAD release

None of the AutoCAD or Civil 3D host checks below have been performed. Keep each item unchecked until a later CAD
release completes and records the host verification.

Record the host version, plugin commit, date, fixture, pass/fail and any DXF serialization differences.

- [x] Record passing [native and managed interop checks](#checks-without-autodesk-access) for F1 through F5.
  Passed locally against the release x64 Rust DLL on 2026-12-03 and re-verified on 2026-12-10 via `CivKit.CadSmoke`
  compiled with VS 2026 Roslyn `csc.exe` on `.NET 10.0.12`.
- [x] Build both release DLL pairs with the Autodesk 2027 references.
  *2026-12-10:* `CivKit.AutoCAD.dll` and `CivKit.Civil3D.dll` compiled cleanly (`-warnaserror`)
  against `C:\Program Files\Autodesk\AutoCAD 2027\{AcCoreMgd,AcDbMgd,AcMgd}.dll` and `.NET 10.0.12` runtime
  assemblies via VS 2026 Roslyn `csc.exe` (used because the `.NET 10 SDK` is absent on this machine), paired with
  freshly built `target/release/civkit_ffi.dll`; staged as `-unverified` candidate ZIPs under
  [release-candidates/v0.2.0-unverified](../../release-candidates/v0.2.0-unverified/README.md).
- [ ] In AutoCAD 2027, load the plugin and run all three commands on copies of [F1 through F5](../../tests/fixtures/dxf/README.md).
  Compare the exported report and schedule with the standalone analysis of the same current drawing exported by the
  host as AutoCAD 2018 ASCII DXF at precision 16. Compare drawing and SI quantities, omission flags, warning codes,
  and CSV rows. Where Autodesk fills header defaults or normalizes entities on open/export, also compare with the
  original fixture's expected values and record the differences. Check F3's planted unit findings and F5's block
  quantities explicitly.
- [ ] With a copied drawing open, add an unsaved 10-unit line on its own layer. Run the commands again and confirm
  that line is included, the drawing filename and modified state are preserved, and the source file hash is unchanged.
- [ ] Verify cancellation leaves no output. Try an existing destination and an unwritable directory. Check that no
  file is replaced, no incomplete output is published and any failure is explained in the command window.
- [ ] Load the plugin in a fresh session with its native DLL absent. Verify that running a command produces a clear
  install diagnostic. Restore the DLL and repeat with a fresh session.
- [ ] Run with network access disabled after the host is ready. Verify the disclaimer appears with each successful
  command and that the operation directories under `CadSnapshots` have been removed.
- [ ] In Civil 3D 2027, load `CivKit.Civil3D.dll` and repeat analysis and both exports on a fixture copy. Include a
  drawing with a Civil object and verify the report describes unsupported content where applicable.

### Scripted AutoCAD 2027 Core Console observation (2026-12-11)

Full interactive AutoCAD 2027 GUI (`acad.exe` dialogs), network-disabled firewall validation, and Civil 3D 2027 remain open, so all six checklist items above stay unchecked. On 2026-12-11, the rebuilt `CivKit.AutoCAD.dll` + `civkit_ffi.dll` (now containing `0bbf64d` `P0-1`/`P1-1`/`P1-2` engine fixes) passed scripted checks inside installed Autodesk AutoCAD 2027 Core Console (`accoreconsole.exe`, `X.60.0.0`):

- **`SECURELOAD = 1` + `TRUSTEDPATHS`:** plugin loaded cleanly via `_NETLOAD` without disabling secure loading.
- **Fixtures `F1–F4` (`CIVKITANALYZE`, `CIVKITREPORT`, `CIVKITSCHEDULE`):** exported JSON reports matched the standalone engine, and exported CSV schedules were byte-identical to `civkit.drawing.schedule_csv`.
- **Fixture `F5` (`f5_blocks_inserts.dxf`) serialization difference:** AutoCAD imported the fixture's `AcDbBlockReference` entry with array codes `70=3, 71=1, 44=2.5` as a 1×1 insert rather than a 3-column array (`PARKING` reported `11` bays / `150 m²` vs standalone engine `13` bays / `175 m²`). Creating a native AutoCAD `MINSERT` (`100=AcDbMInsertBlock`, `70=3`) round-tripped identically between `CivKit.AutoCAD.dll` (`Database.DxfOut` AC1032) and the standalone DXF engine.
- **Unsaved geometry & read-only guarantee:** adding an unsaved 10-unit `LINE` on `CIVKIT_UNSAVED` (`OSMODE 0`) reported `length = 10` without changing the opened fixture's SHA-256 hash.
- **Error paths & cleanup:** cancelling (`Esc` / `*Cancel*`) left zero output files; writing to an existing path or an ACL read-only folder left existing files untouched and removed temporary staging files; loading `CivKit.AutoCAD.dll` without `civkit_ffi.dll` produced the exact native-DLL diagnostic; and `%LOCALAPPDATA%\CivKit\CadSnapshots` contained zero leftover directories afterwards.
