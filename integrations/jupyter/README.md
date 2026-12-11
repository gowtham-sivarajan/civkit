# CivKit notebooks

> **Provenance:** Claude Sonnet 5.5 (`claude-sonnet-5-5`) · first drafted 2026-11-27 11:21 IST · last edited 2026-12-11 IST.

> **Disclaimer.** CivKit results support, and do not replace, the judgement of a qualified engineer.

Example notebooks for the `civkit` Python package. They need only `civkit` and Jupyter, and run offline. A `Result`
or drawing report shown in a cell ends with the disclaimer (Jupyter's rich display); `to_dict()` and the report dict
are the engine's JSON, unchanged.

| Notebook | Shows |
|---|---|
| [01_getting_started.ipynb](01_getting_started.ipynb) | Listing and describing calculations; the three quantity forms; output units and `.to()`; the trace; errors; the JSON contract; Manning normal depth; single-pipe Darcy–Weisbach head loss |
| [02_surveying.ipynb](02_surveying.ipynb) | Compass-rule traverse adjustment; height-of-instrument and rise-and-fall levelling; closure adjustment |
| [03_beam_and_earthwork.ipynb](03_beam_and_earthwork.ipynb) | Simply supported, cantilever, overhanging, fixed-ended, and continuous beams (including conditional inputs and span groups), plus average-end-area and prismoidal earthwork volumes |
| [04_drawing_review.ipynb](04_drawing_review.ipynb) | Read-only DXF quantities, unit findings, JSON report, and a CSV schedule preview |
| [05_roadway_profile.ipynb](05_roadway_profile.ipynb) | FHWA parabolic vertical curve elevations and high point |

The examples are the published cases CivKit is tested against (`tests/reference/`). Per-calculation reference pages
are in [docs/calculations](../../docs/calculations/README.md).

The notebooks are stored without outputs. `bindings/python/tests/test_notebooks.py` (within the 68-test Python suite) runs every code cell across all five notebooks offline against the rebuilt 0.2.0 wheel so they keep working as the engine changes.

On 2026-12-11, `nbconvert.preprocessors.ExecutePreprocessor` executed all code cells across all five notebooks (`01_getting_started.ipynb` 18 cells, `02_surveying.ipynb` 8 cells, `03_beam_and_earthwork.ipynb` 14 cells, `04_drawing_review.ipynb` 6 cells, and `05_roadway_profile.ipynb` 4 cells) against the rebuilt `0.2.0` wheel on Windows x64 (`Python 3.14.10`), alongside `civkit_idle`'s startup and shell-restart import hook test (`15` built-in calculations).
