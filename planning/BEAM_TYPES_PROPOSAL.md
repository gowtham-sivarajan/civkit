# Beam type expansion — roadmap and status

> **Provenance:** First drafted 2026-12-07 by OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`) · last edited 2026-12-09 18:06 IST by Google Gemini (runtime model ID unavailable) · review update 2026-12-16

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
   - Human code and engineering review: reviewed OK 2026-12-16.

2. **Stage 2 — Overhanging simply supported beam (`structural.beam.overhanging` v1): ✅ Implemented (2026-12-09, [ADR 0018](decisions/0018-overhanging-beam.md), D-30).**
   - Statically determinate single main span `[x_A, x_B]` with pin at `A` (`x = L_L`), roller at `B` (`x = L_L + L_m`),
     and optional left/right cantilevers (`overhang_left`, `overhang_right`, total length `L_total = L_L + L_m + L_R`).
   - Supports full-length UDL `w`, point load `P` at `a ∈ [0, L_total]` measured from the left free end, plus optional left/right
     tip point loads `P_L` (requires `overhang_left > 0`) and `P_R` (requires `overhang_right > 0`).
   - Returns uplift-capable `reaction_a` and `reaction_b`, `deflection` (upward `+`), `maximum_shear` & station,
     `maximum_positive_bending_moment`, `maximum_negative_bending_moment`, signed `maximum_bending_moment`, and
     `maximum_bending_moment_position`.
   - Verified against `C13` (`S5` Udoeyo Example 4.4) and `C14` (`S4` StrengthBook Appendix B.1–B.2 superposition).

3. **Stage 3 — Fixed-ended single-span beam (`structural.beam.fixed_ended` v1): ✅ Implemented (2026-12-09, [ADR 0019](decisions/0019-fixed-ended-beam.md), D-31).**
   - Statically indeterminate single span fixed at both walls (`A` at `x = 0`, `B` at `x = L`), supporting full-span UDL
     `w` plus optional downward point load `P` at `a` from `A` (`point_load_position`, required when `point_load > 0`).
   - Returns `reaction_a`, `reaction_b`, counter-clockwise `reaction_moment_a`, clockwise `reaction_moment_b`, upward `+`
     `deflection`, `maximum_shear` & station, `maximum_positive_bending_moment`, signed `maximum_bending_moment`, and
     `maximum_bending_moment_position` (excluding support settlement `Δ` from v1).
   - Verified against `C15` (`S5` Ex 11.1 FEM + `S20` MIT OCW `2.080J` eq. `5.46a`), `C16` (`S5` Ex 11.3 FEM), and `C17`
     (`S20` MIT OCW `2.080J` combined UDL + point load).

4. **Stage 4 — Continuous multi-span beam (`structural.beam.continuous` v1 / [FP-18](FEATURE_PROPOSALS.md#fp-18--continuous-beam-and-2d-frame-stiffness-module)): ✅ Implemented (2026-12-09, [ADR 0020](decisions/0020-continuous-beam.md), D-32).**
   - Multi-span Euler–Bernoulli continuous beam (`N ≥ 2` spans) with `left_support` / `right_support` boundary choices
     (`"pinned"` or `"fixed"`) and `spans` list group (`lengths`, `second_moments`, `udls`, `point_loads`,
     `point_load_positions`).
   - Solves nodal rotations and end moments in `O(N)` via normalized exact slope-deflection tridiagonal elimination and
     returns per-support `support_reactions` & internal `support_moments` (`offset: +1`, length `N + 1`), per-span
     `span_maximum_shears` & `span_maximum_positive_moments` (`offset: 0`, length `N`), and overall `maximum_shear` &
     signed `maximum_bending_moment`.
   - Verified against `C18` (`S5` Ex 10.4), `C19` (`S5` Ex 11.1), and `C20` (`S5` Ex 12.2). Plane frames remain out of
     scope.
   - *(Human code and engineering review across Stages 1–4 `C11–C20`: reviewed OK 2026-12-16. Overhanging support-load cancellation defect `N-1` fixed with regression tests.)*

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
