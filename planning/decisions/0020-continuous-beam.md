# ADR 0020 — Continuous multi-span beam (`structural.beam.continuous` v1)

> **Provenance:** Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 17:47 IST

- **Status:** Accepted (maintainer, 2026-12-09: Stage 4 of [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md)).
- **Date:** 2026-12-09
- **Decision ID:** D-32
- **Relation to earlier decisions:**
  - Extends D-23 ([ADR 0011](0011-list-and-choice-inputs.md)), D-24 ([ADR 0012](0012-validity-basis-and-beam-scope.md)), D-29–D-31 ([ADR 0017](0017-cantilever-beam.md)–[ADR 0019](0019-fixed-ended-beam.md)), and completes [BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md).
  - Applies D-18 ([ADR 0006](0006-open-sources-and-0-1-calculations.md)) against `S5` F. Udoeyo (*Structural Analysis*, Ch. 10–12 worked indeterminate beam examples: Examples 10.4, 11.1, and 12.2).

## Context

Continuous multi-span beams have `N ≥ 2` spans resting on `N + 1` vertical supports (`j = 1..N+1`, no vertical settlement), where spans may differ in length, flexural stiffness `I_k`, uniform distributed load `w_k`, and concentrated span load `P_k` at position `a_k`, and the outer supports (`1` and `N + 1`) may each be either pinned/roller (`θ` free, `M = 0`) or fixed (`θ = 0`, resisting moment allowed). Static equilibrium alone cannot solve the `N − 1` to `N + 1` unknown support moments and reactions.

Under D-23 ([ADR 0011](0011-list-and-choice-inputs.md)), multi-item engineering inputs belong to a named required `Group` with list inputs of matching length and list outputs using declared `ListLength` offsets (`0` per span, `+1` per support), while boundary condition choices must be explicit required choice inputs (`"pinned"` / `"fixed"`) recorded at the start of the trace.

## Decision

1. **Separate calculation ID (`structural.beam.continuous`, v1).** Registered as `ContinuousBeam`.
2. **Inputs (`D-23` choices and `spans` list group, `min_len = 2`).**
   - Choice inputs (required, no default, choices `["pinned", "fixed"]`): `left_support` (outer left support `1`), `right_support` (outer right support `N + 1`). Recorded first in the trace via `Context::choice`.
   - Scalar input: `elastic_modulus` (`E > 0`, `Pa`, display `GPa`).
   - Required list group `spans` (`item: "span"`, `min_len: 2`, ordered left to right):
     - `lengths` (`m`, `domain: > 0`)
     - `second_moments` (`m^4`, display `mm^4`, `domain: > 0`)
     - `udls` (`N/m`, display `kN/m`, `domain: >= 0`; pass `0` on spans without UDL)
     - `point_loads` (`N`, display `kN`, `domain: >= 0`; pass `0` on spans without a concentrated load)
     - `point_load_positions` (`m`, `domain: >= 0`; measured from left end of each span `k`; `compute` checks `0 ≤ a_k ≤ L_k` per item and emits `OUT_OF_DOMAIN` with `index: Some(k)` when `a_k > L_k`)
3. **Matrix stiffness tridiagonal solver and outputs.**
   - Uses standard 1D Euler–Bernoulli Hermite beam elements (`k_11 = k_22 = 4·EI_k/L_k`, `k_12 = k_21 = 2·EI_k/L_k`) with exact fixed-end moments (`w_k·L_k²/12 + P_k·a_k·b_k²/L_k²`, etc.). Since nodal vertical translations vanish at all `N + 1` supports, the global rotational stiffness system `K·θ = −ΣFEM` is strictly diagonally dominant and tridiagonal, solved directly in `O(N)` time and `O(N)` memory via Thomas elimination (`N ≤ MAX_LIST_LEN = 10,000`).
   - Support list outputs (`group: "spans", offset: +1, item: "support"`, `N + 1` entries):
     - `support_reactions` (`N`, display `kN`, upward positive; negative if uplift occurs)
     - `support_moments` (`N*m`, display `kN*m`, sagging positive / hogging negative; `0` at pinned outer ends)
   - Span list outputs (`group: "spans", offset: 0, item: "span"`, `N` entries):
     - `span_maximum_shears` (`N`, display `kN`, peak `|V|` within span `k`)
     - `span_maximum_positive_moments` (`N*m`, display `kN*m`, peak sagging moment `≥ 0` inside span `k`)
   - Global scalar outputs:
     - `maximum_shear` (`N`, display `kN`)
     - `maximum_bending_moment` (`N*m`, display `kN*m`, **signed** bending moment of greatest `|M|` across all supports and interior span maxima)
4. **Desktop multi-length table support.** `apps/desktop/src/worksheet.js` groups list output tables by `(group, offset, item)` so `support` (`N + 1`) and `span` (`N`) list outputs render in separate aligned tables rather than sharing one length assumption.
5. **Validity basis (`D-24`).** Uses `NO_VALIDITY_RANGE` (linear-elastic Euler–Bernoulli theory without vertical support settlement).

## Consequences

- Completes Stages 1–4 of the structural beam expansion roadmap ([BEAM_TYPES_PROPOSAL.md](../BEAM_TYPES_PROPOSAL.md)).
- Handles arbitrary `N ≥ 2` spans (verified against `S5` Udoeyo Examples 10.4, 11.1, and 12.2 across pinned/pinned equal-span, fixed/fixed asymmetric-UDL, and pinned/pinned unequal-`I` combined-load beams).
- Deflection at arbitrary along-beam stations and support settlement inputs remain clean future additions (`v2` or dedicated query outputs) without changing `v1`.
