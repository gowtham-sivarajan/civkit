# Beam type expansion — roadmap and status

> **Provenance:** First drafted 2026-12-07 by OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`) · last edited 2026-12-09 04:46 IST by Google Gemini (runtime model ID unavailable)

This tracks structural beam expansion beyond `structural.beam.simply_supported`. Each type requires qualifying openly
licensed worked examples, an explicit sign-convention decision record, and an accepted descriptor before
implementation (D-18, D-20, D-24).

## Staged expansion sequence

1. **Stage 1 — Cantilever beam (`structural.beam.cantilever` v1): ✅ Implemented (2026-12-09, [ADR 0017](decisions/0017-cantilever-beam.md), D-29).**
   - Fixed support at `A` (`x = 0`), free end at `B` (`x = L`); full-span downward UDL `w` plus one downward point
     load `P` at distance `a` from `A` (`point_load_position`, required when `point_load > 0`).
   - Returns `reaction_a` (`N`), `reaction_moment_a` (`N*m`, counter-clockwise holding moment), `deflection` (`m`,
     upward positive), `free_end_slope` (`rad`, counter-clockwise positive), `maximum_shear` (`N`),
     `maximum_shear_position` (`m`), signed hogging `maximum_bending_moment` (`N*m`), and
     `maximum_bending_moment_position` (`m`).
   - Verified against open reference cases `C11` (`S5` Udoeyo Example 7.11) and `C12` (`S5` Udoeyo Example 4.2) and
     cross-checked against `S4` StrengthBook Appendix B.2 closed forms; unit and branch-continuity tests pass.
   - Human code and engineering review remain pending.

2. **Stage 2 — Overhanging simply supported beam (`structural.beam.overhanging`, next).**
   - Statically determinate beam with pin/roller supports and one or two free overhanging cantilevers.
   - Open sources already identified in [REFERENCE_SOURCES.md](REFERENCE_SOURCES.md):
     - `S5` F. Udoeyo (*Structural Analysis*, §1.7 Example 7.6 — combined-load single-overhang deflection by
       singularity functions).
     - `S4` J. Lord et al. (*Strength of Materials*, Chapter 7 Examples 7.4 and 7.5 — overhang shear and moment
       diagrams with mixed UDL and concentrated loads).
   - **Scope questions to decide before coding:**
     - Single overhang beyond `B` (`span_main` + `overhang_right`) vs double overhang (`overhang_left`, `span_main`,
       `overhang_right`), rather than an ambiguous total length.
     - Whether v1 UDL acts over main span + overhangs uniformly or accepts separate overhang UDL intensity, and how
       point-load stations are constrained (`0 ≤ a ≤ L_total`).
     - Reporting both maximum positive sagging moment and maximum negative hogging moment (over the support) vs single
       signed extreme `|M|_max` with station.

3. **Stage 3 — Fixed-ended single-span beam (`structural.beam.fixed_ended`, planned).**
   - Statically indeterminate single span fixed at both ends (`A` at `x = 0`, `B` at `x = L`), requiring fixed-end
     moment reactions (`reaction_moment_a`, `reaction_moment_b`) alongside vertical reactions (`reaction_a`, `reaction_b`).
   - Candidate open sources to confirm and extract before drafting descriptor:
     - `S4` StrengthBook Chapter 11 Slope-Deflection / Superposition sections and `S5` Udoeyo Chapter 1.11
       (`Slope-Deflection Method` / `Fixed-End Moments` tables and worked numerical checks).
   - **Scope questions to decide before coding:** signed moment convention for fixed-end reaction moments vs internal
     hogging at walls and sagging at interior points, plus whether end settlement (`Δ`) stays out of v1.

4. **Stage 4 — Continuous beam (`structural.beam.continuous` / [FP-18](FEATURE_PROPOSALS.md#fp-18--continuous-beam-and-2d-frame-stiffness-module), later).**
   - Multi-span statically indeterminate beam using the matrix stiffness / slope-deflection method over list inputs
     (`spans`, uniform loads per span, optional settlement/EI lists per D-23 list groups).
   - Plane frames remain out of this beam sequence.

## Design guardrails

- Give each support condition its own calculation ID and descriptor. Do not collapse incompatible boundary conditions
  and irrelevant reaction outputs behind one ID.
- Keep sign conventions explicit: downward loads (`w ≥ 0`, `P ≥ 0`), upward-positive deflection (`y`),
  counter-clockwise-positive rotation (`θ`) and left-wall resisting moment (`M_A`), and signed internal bending moment
  at the station of greatest absolute magnitude (hogging negative, sagging positive).
- Share small, tested domain and rigidity helpers inside `structural.rs` while keeping closed-form physics and traces
  crystal-clear per beam type.
- Before implementing Stage 2, Stage 3, or Stage 4, re-derive published worked examples from openly licensed sources
  (D-18) and confirm descriptor conventions (D-20, D-24).
