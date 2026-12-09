# ADR 0018 — Overhanging single-span beam (`structural.beam.overhanging` v1)

> **Provenance:** Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 17:47 IST

- **Status:** Accepted (maintainer, 2026-12-09: Stage 2 of [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md)).
- **Date:** 2026-12-09
- **Decision ID:** D-30
- **Relation to earlier decisions:**
  - Extends D-24 and D-25 ([ADR 0012](0012-validity-basis-and-beam-scope.md)), D-29 ([ADR 0017](0017-cantilever-beam.md)), and the separate-ID design in [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md).
  - Applies D-18 ([ADR 0006](0006-open-sources-and-0-1-calculations.md)) against open references `S5` F. Udoeyo (*Structural Analysis*) and `S4` J. Lord et al. (*Strength of Materials*, Appendix B), plus `S20` MIT OCW `2.080J` (singularity integration).

## Context

`structural.beam.simply_supported` v1 handles a single span supported at both ends (`A` at `x = 0`, `B` at `x = L`). Overhanging beams add one or two unrestrained cantilever extensions beyond support `A` (`overhang_left ≥ 0`) and/or support `B` (`overhang_right ≥ 0`). Unlike a simply supported beam, an overhanging beam develops **negative (hogging) bending moment** over the support(s) alongside positive (sagging) bending moment in the interior span, can undergo support uplift (negative vertical reaction), and regularly carries concentrated tip loads on the overhanging ends simultaneously with main-span loads.

## Decision

1. **Separate calculation ID (`structural.beam.overhanging`, v1).** Registered as `OverhangingBeam` with its own descriptor, ADR, reference cases (`tests/reference/structural.beam.overhanging/`), and generated page.
2. **Coordinate origin and inputs.**
   - Transverse position `x` is measured from the **left free end** of the beam (`0 ≤ x ≤ L_total`), where `L_total = overhang_left + main_span + overhang_right`. Support `A` sits at `x_A = overhang_left` and support `B` sits at `x_B = overhang_left + main_span`.
   - Geometry inputs: `main_span` (`L > 0`, required), `overhang_left` (`L_l ≥ 0`, optional, default `0`), `overhang_right` (`L_r ≥ 0`, optional, default `0`). The engine enforces `overhang_left + overhang_right > 0` (`OUT_OF_DOMAIN` when both are zero, directing callers to `structural.beam.simply_supported`).
   - Downward load inputs (all optional, default `0`): `udl` (`w ≥ 0`, full beam length `0..L_total`), `point_load` (`P ≥ 0`) at `point_load_position` (`0 ≤ a ≤ L_total`, conditionally required when `point_load > 0`), `overhang_left_point_load` (`P_l ≥ 0`, applied at left tip `x = 0`, requiring `overhang_left > 0` when `> 0`), and `overhang_right_point_load` (`P_r ≥ 0`, applied at right tip `x = L_total`, requiring `overhang_right > 0` when `> 0`).
   - Stiffness and station inputs: `elastic_modulus` (`E > 0`), `second_moment` (`I > 0`), `position` (`0 ≤ x ≤ L_total`).
3. **Exact singularity solution and sign conventions.**
   - Support reactions `reaction_a` and `reaction_b` (upward positive, `N` / `kN`) are determined by static equilibrium (`ΣM_A = 0`, `ΣF_y = 0`). Negative values represent downward hold-down uplift reactions.
   - Elastic deflection `deflection` (upward positive, negative downward, `m` / `mm`) is solved analytically via continuous double integration of `EI·y''(x) = M(x)` using Macaulay singularity brackets with boundary conditions `y(x_A) = 0` and `y(x_B) = 0`.
   - Shear extrema report `maximum_shear` (`|V|` peak, `≥ 0`) and `maximum_shear_position` (left-to-right tie-break).
   - Bending-moment outputs report `maximum_positive_bending_moment` (`≥ 0`), `maximum_negative_bending_moment` (`≤ 0`), and the signed extreme `maximum_bending_moment` with `maximum_bending_moment_position` at the station of greatest `|M|`.
4. **Validity basis (`D-24`).** Uses `NO_VALIDITY_RANGE` (exact linear-elastic Euler–Bernoulli theory without empirical cap).

## Consequences

- Handles left-only, right-only, and double overhangs uniformly, matching `S5` Udoeyo Example 4.4 (`overhang_right` with full UDL, main-span point load, and tip load) and closed-form deflection benchmarks (`S4` / `S20`) identically.
- Existing `simply_supported` and `cantilever` contracts are unchanged.
