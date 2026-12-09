# ADR 0017 — Cantilever beam (`structural.beam.cantilever` v1)

> **Provenance:** Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 04:33 IST

- **Status:** Accepted (maintainer, 2026-12-09: Stage 1 of the beam expansion roadmap approved to implement
  `structural.beam.cantilever` v1 end-to-end while detailing Stages 2–4 in
  [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md)).
- **Date:** 2026-12-09
- **Decision ID:** D-29
- **Relation to earlier decisions:**
  - Extends D-24 and D-25 ([ADR 0012](0012-validity-basis-and-beam-scope.md)) and follows the separate-ID design
    and sign-convention guardrails in [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md).
  - Applies D-18 ([ADR 0006](0006-open-sources-and-0-1-calculations.md)) using open textbook worked examples and
    closed-form tables already registered in [REFERENCE_SOURCES.md](../REFERENCE_SOURCES.md) (`S4` and `S5`).

## Context

`structural.beam.simply_supported` v1 covers a single-span beam on a pin at `A` (`x = 0`) and a roller at `B`
(`x = L`). Practising engineers and the beam roadmap ([BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md)) require
cantilever analysis as the first beam expansion stage (`cantilever → overhanging → fixed-ended → continuous`).

A cantilever differs structurally from a simply supported beam in two contract-visible ways:

1. Support `A` is fixed rather than pinned (`reaction_a` vertical upward force, `reaction_moment_a` resisting wall
   moment, zero rotation `θ_A = 0` at `A`, and non-zero `free_end_slope` at free end `B`), whereas end `B` has no
   vertical reaction.
2. Under downward loads (`w ≥ 0`, `P ≥ 0`), internal bending moment is hogging (negative) across the loaded span and
   reaches its largest absolute magnitude at the fixed support `A` (`x = 0`).

Trying to multiplex both boundary-condition systems through a support-condition choice on `simply_supported` would
force mutually irrelevant outputs (`reaction_b`, `end_slope_a` vs `reaction_moment_a`, `free_end_slope`) into one
descriptor and break the schema's non-null scalar output invariant.

## Decision

1. **Separate calculation ID (`structural.beam.cantilever`, v1).** Cantilever beams get their own descriptor,
   calculation struct (`CantileverBeam`), reference folder (`tests/reference/structural.beam.cantilever/`), and docs,
   sharing domain/unit/rigidity helpers cleanly inside `crates/civkit-core/src/calcs/structural.rs` without touching
   `structural.beam.simply_supported`.
2. **Inputs and loading model (v1).** Mirrors `structural.beam.simply_supported` so forms, unit choices, and callers
   stay uniform:
   - `span` (`L > 0`), `udl` (`w ≥ 0`, full span, default `0`), `point_load` (`P ≥ 0`, default `0`),
     `point_load_position` (`0 ≤ a ≤ L`, measured from fixed end `A`; conditionally required when `point_load > 0`),
     `elastic_modulus` (`E > 0`), `second_moment` (`I > 0`), `position` (`0 ≤ x ≤ L`, measured from fixed end `A`).
   - All loads act downward; all transverse positions are measured from the fixed wall `A` (`x = 0`) toward the free
     end `B` (`x = L`).
3. **Outputs and sign conventions.**
   - `reaction_a` (`N`, default `kN`): upward vertical force at fixed support `A`, `w·L + P`.
   - `reaction_moment_a` (`N*m`, default `kN*m`): counter-clockwise holding moment applied by fixed support `A`,
     `w·L²/2 + P·a` (positive when resisting downward loads).
   - `deflection` (`m`, default `mm`): upward-positive vertical displacement at `x` (negative downward) by superposition
     of full-span UDL and piecewise (`x ≤ a` vs `x > a`) point-load Euler–Bernoulli formulas.
   - `free_end_slope` (`rad`): counter-clockwise-positive slope `θ_B` at free end `B` (`x = L`), negative under
     downward loads: `−(w·L³/(6·EI) + P·a²/(2·EI))`.
   - `maximum_shear` (`N`, default `kN`) and `maximum_shear_position` (`m`): maximum absolute internal shear over
     `0 < x < L`, `|V_A+| = w·L + P` (or `w·L` if `a = 0`, matching `simply_supported`'s rule that a point load directly
     on a support enters the support directly without inducing interior beam shear), at `x = 0`.
   - `maximum_bending_moment` (`N*m`, default `kN*m`) and `maximum_bending_moment_position` (`m`): **signed** internal
     bending moment at the station of greatest absolute magnitude, `M_max = −(w·L²/2 + P·a)` at `x = 0` (so hogging
     moments remain negative while magnitude equals `reaction_moment_a`).
4. **Worked open references (`D-18`) and validity (`D-24`).**
   - Validated against published open examples `S5` F. Udoeyo (*Structural Analysis*, Examples 4.2 and 7.11,
     `CC BY-NC-ND 4.0`) and closed-form elastic-curve tables in `S4` J. Lord et al. (*Strength of Materials*, Virginia
     Tech, Appendix B.2, `CC BY-NC-SA 4.0`).
   - Carries the D-24 statement verbatim (`NO_VALIDITY_RANGE`) since no source states an empirical code validity cap
     beyond linear-elastic Euler–Bernoulli domain constraints.
5. **AI provenance rule amendment.** Extends `crates/civkit-core/tests/reference_cases.rs` provenance check to
   recognize `gemini` alongside `claude` and `gpt-` so Gemini-authored reference cases record their true model
   family under ADR 0003.

## Consequences

- `structural.beam.simply_supported` results, schema, and behavior are completely unchanged.
- `C11` (`udoeyo-ex7-11`) and `C12` (`udoeyo-ex4-2`) establish full-scale regression coverage across reactions, fixed
  moment, shear, hogging moment, slope, and deflection in both US customary and SI units, pending human engineering
  sign-off alongside the 2026-12-07 calculation batch.
- Later cantilever enhancements (applied end moments, partial UDLs, triangular loads) can bump to `v2` or add optional
  default-zero inputs without breaking `v1`.
