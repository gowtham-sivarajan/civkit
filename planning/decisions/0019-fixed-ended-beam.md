# ADR 0019 — Fixed-ended single-span beam (`structural.beam.fixed_ended` v1)

> **Provenance:** Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 17:47 IST

- **Status:** Accepted (maintainer, 2026-12-09: Stage 3 of [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md)).
- **Date:** 2026-12-09
- **Decision ID:** D-31
- **Relation to earlier decisions:**
  - Extends D-24 and D-25 ([ADR 0012](0012-validity-basis-and-beam-scope.md)), D-29 ([ADR 0017](0017-cantilever-beam.md)), D-30 ([ADR 0018](0018-overhanging-beam.md)), and [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md).
  - Applies D-18 ([ADR 0006](0006-open-sources-and-0-1-calculations.md)) against `S5` F. Udoeyo (*Structural Analysis*, Chapter 11 fixed-end moment tables and worked values in Examples 11.1 and 11.3) and `S20` MIT OCW `2.080J / 1.573J` (closed-form clamped-clamped Euler–Bernoulli deflection, Lecture 5 eqs. 5.46–5.47 and Problem Set 7 Problem 8-2).

## Context

A single-span beam rigidly fixed (clamped) at both ends `A` (`x = 0`) and `B` (`x = L`) is statically indeterminate to the second degree. Because neither translation nor rotation can occur at `x = 0` or `x = L` (`y(0) = y'(0) = y(L) = y'(L) = 0`), fixed-end resisting moments develop at both walls, reducing midspan deflection and shifting the largest magnitude bending moments to the ends under full uniform loading or asymmetric concentrated loading.

## Decision

1. **Separate calculation ID (`structural.beam.fixed_ended`, v1).** Registered as `FixedEndedBeam` with its own descriptor, ADR, reference cases (`tests/reference/structural.beam.fixed_ended/`), and generated documentation.
2. **Inputs (v1).** Identical input set to `simply_supported` and `cantilever`:
   `span` (`L > 0`), `udl` (`w ≥ 0`, full span, default `0`), `point_load` (`P ≥ 0`, default `0`), `point_load_position` (`0 ≤ a ≤ L` from left support `A`; conditionally required when `point_load > 0`), `elastic_modulus` (`E > 0`), `second_moment` (`I > 0`), `position` (`0 ≤ x ≤ L`).
3. **Closed-form Euler–Bernoulli equations and sign conventions.** With `b = L − a`:
   - `reaction_moment_a` = `w·L²/12 + P·a·b²/L²` (`N*m`, display `kN*m`, counter-clockwise resisting wall moment at `A`, positive under downward loads; internal moment `M(0) = −reaction_moment_a`).
   - `reaction_moment_b` = `w·L²/12 + P·a²·b/L²` (`N*m`, display `kN*m`, clockwise resisting wall moment at `B`, positive under downward loads; internal moment `M(L) = −reaction_moment_b`).
   - `reaction_a` = `w·L/2 + P·b²·(3·a + b)/L³`, `reaction_b` = `w·L/2 + P·a²·(a + 3·b)/L³` (upward vertical reactions, `N` / `kN`).
   - `deflection` = `−w·x²·(L − x)²/(24·EI)` superimposed with piecewise `y_P(x)` (`−P·b²·x²·(3·a·L − (3·a + b)·x)/(6·L³·EI)` for `x ≤ a`, symmetric with `x ↔ L − x` and `a ↔ b` for `x > a`; upward positive, `m` / `mm`).
   - `maximum_shear` and `maximum_shear_position`: peak `|V|` across open interior `(0, L)`. If `a = 0` or `a = L`, the point load enters that fixed wall directly without inducing interior shear.
   - `maximum_positive_bending_moment`: peak sagging moment (`≥ 0`) at zero-shear interior points / `x = a`.
   - `maximum_bending_moment` and `maximum_bending_moment_position`: **signed** internal bending moment at the station of greatest `|M|` over `0 ≤ x ≤ L` (smallest `x` on ties).
4. **Validity basis (`D-24`).** Uses `NO_VALIDITY_RANGE` (exact linear-elastic Euler–Bernoulli theory).

## Consequences

- Completes the deterministic single-span fixed-end calculation before general multi-span indeterminate analysis in Stage 4 (`structural.beam.continuous`).
- `reaction_moment_a` and `reaction_moment_b` follow `CantileverBeam`'s magnitude-positive resisting support moment convention while internal bending moment outputs preserve the sagging-positive / hogging-negative structural convention.
