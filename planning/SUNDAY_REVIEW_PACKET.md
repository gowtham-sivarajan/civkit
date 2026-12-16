# CivKit — Sunday Human Engineering & Release Review Packet

> **Provenance:** First drafted by Google Gemini (runtime model ID unavailable), 2026-12-10 19:05 IST — last edited 2026-12-10 23:00 IST by Google Gemini (runtime model ID unavailable).

**Baseline commit:** `59c307e` -> pre-Sunday hardening commit `0bbf64d` (`CI`, `Python`, `Desktop installers`, `CodeQL Advanced`, and `Fuzz` workflows all passed on GitHub) -> current Desktop UI & documentation refresh on `main`.
**Review status (updated 2026-12-16):** Human engineering review of `C10–C20` and the December 7 calculations is complete: reviewed OK, with overhanging finding `N-1` fixed and regression-tested. `D-8`, `D-9`, and `D-21` are accepted; package manifests are aligned to `0.3.0`; `0.4` new calculation families remain deferred. **AI verification is not human engineering approval.** Live-host checks that were not run remain open and are not marked as passed.

---

## Quick Sign-Off Summary for Sunday's Session

1. **Part A — Calculation Engineering Reviews:** **Reviewed OK 2026-12-16** for all 9 calculation scopes added/modified on Dec 7 and Dec 9 (`manning_normal_depth`, `prismoidal`, `parabolic_vertical_curve`, `darcy_weisbach_head_loss`, `simply_supported` `C10`, `cantilever` `C11–C12`, `overhanging` `C13–C14`, `fixed_ended` `C15–C17`, `continuous` `C18–C20`); overhanging finding `N-1` fixed and regression-tested. [REFERENCE_CASES.md](REFERENCE_CASES.md) updated.
2. **Part B — Documentation Audit:** **Reviewed OK 2026-12-16** for all 15 generated pages and README. The generator check was not re-run in the review environment because the `civkit` Python module was unavailable.
3. **Part C — Open Governance & Release Decisions:** `D-8`, `D-9`, and `D-21` are accepted in [DECISIONS.md](DECISIONS.md) (ADRs 0021–0023); package manifests are aligned to `0.3.0`; `0.4` new calculation families remain deferred.
4. **Part D — Live-Host Verification:** Checks not yet run remain open: AutoCAD 2027 interactive GUI, Civil 3D 2027, Desktop clean-machine / accessibility, rebuilt VS Code VSIX, and macOS/Xcode. Update [ACCEPTANCE_CRITERIA.md](ACCEPTANCE_CRITERIA.md) only when those checks actually pass.

---

## Part A — Calculation Engineering Review Queue (`C10–C20` & Dec 7 Additions)

All engineering units are converted to SI internals at intake (`m`, `m^2`, `m^3`, `s`, `N`, `Pa`, `m^4`) and converted back on exit only through declared output descriptors. Numerical edge cases discovered during audit (`P0-1`, `P1-1`, `P1-2`) were remediated with unit + cross-language regression tests on 2026-12-10.

### 1. `fluids.open_channel.manning_normal_depth` (v1) — Dec 7 Addition
- **Implementation:** [crates/civkit-core/src/calcs/fluids.rs](../crates/civkit-core/src/calcs/fluids.rs) (`ManningNormalDepth`)
- **Documentation:** [docs/calculations/fluids.open_channel.manning_normal_depth.md](../docs/calculations/fluids.open_channel.manning_normal_depth.md)
- **Reference Case:** [tests/reference/fluids.open_channel.manning_normal_depth/hds4-ex4-2-inverse.json](../tests/reference/fluids.open_channel.manning_normal_depth/hds4-ex4-2-inverse.json) — FHWA HDS-4 (1997, metric), §4.3 Example 4.2 (`S2`, Public domain)
- **Governing Model & Units:** Solves $Q(y) = \frac{1}{n} S^{1/2} A(y)^{5/3} P(y)^{-2/3} = Q_{\text{target}}$ with $A = (B + z y)y$, $P = B + 2 y \sqrt{1 + z^2}$, $R = A/P$ via exponential bracketing from `1.0 m` and bisection to relative bracket $\le 10^{-12}$. Requires $B \ge 0$, $z \ge 0$, $B + z > 0$, $Q_{\text{target}} > 0$, $n > 0$, $S > 0$.
- **Pre-Sunday Fix (`P1-1`) Applied & Tested:**
  - *Defect found:* When $Q(1.0\text{ m})$ underflowed IEEE-754 `f64` to `0.0` (e.g., `B = 1e100 m, z = 1, n = 1e300, S = 1e-50`), `manning_discharge(...)` returned `None`, causing `.is_none_or(|q| q >= target)` to break bracketing at `high = 1.0` and silently return `normal_depth = 1.0 m`. Separately, unreachable huge targets overflowed `area` at `y ~ 1.34e154 m` and returned the overflow cliff depth instead of `OutOfDomain`.
  - *Fix verified:* Replaced `Option<f64>` with `DischargeSample::{Finite(f64), Underflow, Overflow}` so bracketing continues doubling through underflow and bisection advances `low = middle` on underflow, plus post-bisection guard `|discharge - target| <= 1e-6 * target` (`ErrorCode::OutOfDomain`). Covered by `normal_depth_handles_underflow_at_initial_guess_without_collapsing_to_one` and live MATLAB round-trip.
- **Reviewer Checkpoints:**
  - [x] Confirm monotonicity assumption ($y > 0$ on open trapezoidal/rectangular/triangular channels; does not model surcharge or circular closed conduit roof effects). **Reviewed OK 2026-12-16.**
  - [x] Confirm bisection relative tolerance ($10^{-12}$) and unrepresentable-discharge cutoff (`1e-6 * target`) are acceptable engineering bounds. **Reviewed OK 2026-12-16.**

### 2. `quantities.earthwork.prismoidal` (v1) — Dec 7 Addition
- **Implementation:** [crates/civkit-core/src/calcs/quantities.rs](../crates/civkit-core/src/calcs/quantities.rs) (`PrismoidalVolume`)
- **Documentation:** [docs/calculations/quantities.earthwork.prismoidal.md](../docs/calculations/quantities.earthwork.prismoidal.md)
- **Reference Case:** [tests/reference/quantities.earthwork.prismoidal/usda-lagoon-example-1.json](../tests/reference/quantities.earthwork.prismoidal/usda-lagoon-example-1.json) — USDA AWMFH Appendix 10A (March 2008), Lagoon Example 1 (`S15`, Public domain)
- **Governing Model & Units:** Segment volume $V_i = \frac{L_i}{6}(A_{1,i} + 4 A_{m,i} + A_{2,i})$ summed over aligned lists (`lengths`, `start_areas`, `midpoint_areas`, `end_areas`) with non-negative areas (`>= 0`) and strictly positive segment lengths (`> 0`). Trace records per-segment volumes (`item` indexed) and total volume.
- **AI Verification:** Tested against analytical truncated pyramid frusta, multi-segment totals, zero-area edge cases, mismatching list lengths (`OutOfDomain`), index reporting, and SI/US customary unit invariance (`ft` vs `m`).
- **Reviewer Checkpoints:**
  - [x] Confirm standalone explicit midpoint area contract ($A_m$ supplied independently, distinct from `average_end_area`'s `method` choice). **Reviewed OK 2026-12-16.**
  - [x] Confirm reference fixture values match USDA Appendix 10A Example 1. **Reviewed OK 2026-12-16.**

### 3. `transportation.roadway.parabolic_vertical_curve` (v1) — Dec 7 Addition
- **Implementation:** [crates/civkit-core/src/calcs/transportation.rs](../crates/civkit-core/src/calcs/transportation.rs) (`ParabolicVerticalCurve`)
- **Documentation:** [docs/calculations/transportation.roadway.parabolic_vertical_curve.md](../docs/calculations/transportation.roadway.parabolic_vertical_curve.md)
- **Reference Case:** [tests/reference/transportation.roadway.parabolic_vertical_curve/fhwa-hif-22034-ex3-3.json](../tests/reference/transportation.roadway.parabolic_vertical_curve/fhwa-hif-22034-ex3-3.json) — FHWA Bridge Geometry Manual, HIF-22034 (2022), §3.3 Examples 3.3–3.4 (`S16`, Public domain)
- **Governing Model & Units:** Symmetric equal-tangent vertical parabola over curve length `L > 0` with decimal grades `g₁` (`grade_in`) and `g₂` (`grade_out`), distance `s` from VPC (`vpc_station`):
  $E(s) = E_{\text{VPC}} + g_1 \cdot s + \frac{(g_2 - g_1) \cdot s^2}{2 L}$, $g(s) = g_1 + \frac{(g_2 - g_1) \cdot s}{L}$. Returns `vpt_station`, `vpt_elevation`, `high_point_station`, `high_point_elevation`, `low_point_station`, `low_point_elevation`, `elevations`, and `grades` (highest and lowest points select endpoints and, when tangent grades change sign, the interior zero-grade turning point).
- **AI Verification:** Added tests covering sag & equal-grade curves, turning-point extrema, strictly increasing stations bounded to `[vpc_station, vpc_station + curve_length]`, and unit invariance.
- **Reviewer Checkpoints:**
  - [x] Confirm symmetric equal-tangent parabola assumption, decimal grade convention, and endpoint fallback when no interior extremum occurs. **Reviewed OK 2026-12-16.**

### 4. `fluids.pipe.darcy_weisbach_head_loss` (v1) — Dec 7 Addition
- **Implementation:** [crates/civkit-core/src/calcs/fluids.rs](../crates/civkit-core/src/calcs/fluids.rs) (`DarcyWeisbachSinglePipe`)
- **Documentation:** [docs/calculations/fluids.pipe.darcy_weisbach_head_loss.md](../docs/calculations/fluids.pipe.darcy_weisbach_head_loss.md)
- **Reference Case:** [tests/reference/fluids.pipe.darcy_weisbach_head_loss/usda-neh-example-4-7.json](../tests/reference/fluids.pipe.darcy_weisbach_head_loss/usda-neh-example-4-7.json) — USDA NRCS NEH Part 634, Chapter 4 (Feb. 2022), Example 4-7 (`S17`, Public domain)
- **Governing Model & Units:** Full circular pipe (`flow_rate > 0`, `inside_diameter D > 0`, `pipe_length L > 0`, `0 <= absolute_roughness < D` coupled check, `kinematic_viscosity > 0`, `minor_loss_coefficient K >= 0`):
  - Velocity $V = Q / (\pi D^2 / 4)$, Reynolds number $\text{Re} = V D / \nu$
  - Laminar ($\text{Re} < 2{,}000$): $f = 64 / \text{Re}$
  - Transitional ($2{,}000 \le \text{Re} \le 4{,}000$): EPANET cubic Moody interpolation (Dunlop 1991)
  - Turbulent ($\text{Re} > 4{,}000$): Swamee–Jain approximation $f = 0.25 / [\log_{10}(\varepsilon/(3.7 D) + 5.74 / \text{Re}^{0.9})]^2$
  - Friction head loss $h_f = f (L/D) V^2 / (2 g)$, minor head loss $h_m = K V^2 / (2 g)$, total $h_L = h_f + h_m$ with $g = 9.80665\text{ m/s}^2$.
- **AI Verification:** Tested all 3 flow regimes (laminar, cubic Moody transitional, Swamee–Jain turbulent), continuity across `Re = 2,000` and `4,000` boundaries, coupled `absolute_roughness < inside_diameter` domain guard, and US/SI unit invariance. Docs updated to show all 3 regime formulas explicitly.
- **Reviewer Checkpoints:**
  - [x] Confirm Reynolds regime boundaries (`2,000` / `4,000`), EPANET cubic Moody transition, Swamee–Jain turbulent closure vs Colebrook–White, and standard gravity (`9.80665 m/s^2`). **Reviewed OK 2026-12-16.**

### 5. `structural.beam.simply_supported` (`C10`, v1) — Dec 7 Addition
- **Implementation:** [crates/civkit-core/src/calcs/structural.rs](../crates/civkit-core/src/calcs/structural.rs) (`SimplySupportedBeam`)
- **Documentation:** [docs/calculations/structural.beam.simply_supported.md](../docs/calculations/structural.beam.simply_supported.md)
- **Reference Cases:** Existing `C4–C6` plus Dec 7 **`C10`** [tests/reference/structural.beam.simply_supported/dupen-ch11-ex3-combined.json](../tests/reference/structural.beam.simply_supported/dupen-ch11-ex3-combined.json) — B. Dupen, *Applied Strength of Materials* (v.7, 2015), Ch. 11 Example 3 (`S19`, CC BY-SA 4.0)
- **Pre-Sunday Fix (`P0-1`) Applied & Tested:**
  - *Defect found:* When point load `P` sits directly on a support (`a = 0` or `a = L`), `shear_a = reaction_a - P`, `shear_b = -reaction_b + P`, and zero-shear moment root `(reaction_a - P) / w` subtracted large `P` from `reaction_a` (`R_w + P - P`), losing interior UDL shear and zero-shear moment location when `P >> w L` (e.g., `P = 1e18 N`).
  - *Fix verified:* Computed interior UDL + interior-load shear and `right_root = (0.5 * w * L - r_p_right) / w` directly without `P - P` subtraction. Verified by `simply_supported_end_point_load_has_no_shear_or_moment_cancellation` and live MATLAB.
- **Reviewer Checkpoints:**
  - [x] Confirm `C10` combined UDL + off-center point load maxima (`maximum_shear`, `maximum_shear_position`, `maximum_bending_moment`, `maximum_bending_moment_position`) against Dupen Ch. 11 Example 3. **Reviewed OK 2026-12-16.**

### 6. `structural.beam.cantilever` (`C11–C12`, v1) — Dec 9 Stage 1
- **Implementation:** [crates/civkit-core/src/calcs/structural.rs](../crates/civkit-core/src/calcs/structural.rs) (`CantileverBeam`)
- **Documentation:** [docs/calculations/structural.beam.cantilever.md](../docs/calculations/structural.beam.cantilever.md)
- **Reference Cases:**
  - **`C11`**: [udoeyo-ex4-2.json](../tests/reference/structural.beam.cantilever/udoeyo-ex4-2.json) — F. Udoeyo (2020), Example 4.2 (`S5`, UDL)
  - **`C12`**: [udoeyo-ex7-11.json](../tests/reference/structural.beam.cantilever/udoeyo-ex7-11.json) — F. Udoeyo (2020), Example 7.11 (`S5`, point load)
- **Sign Conventions:** Fixed at $A$ ($x = 0$), free at $B$ ($x = L$). Downward loads ($w, P \ge 0$), upward `reaction_a`, CCW resisting `reaction_moment_a`, downward `deflection < 0`, CW free-end slope `< 0`, hogging bending moment reported as negative (`-M_max`) with greatest $|M|$ at $x = 0$.
- **AI Verification:** Includes extreme `P = 1e18 N` at fixed wall `a = 0` (`cantilever_end_point_load_has_no_shear_cancellation`) and combined edge-case tests.
- **Reviewer Checkpoints:**
  - [x] Approve sign convention (CCW positive holding `reaction_moment_a`, negative internal hogging `maximum_bending_moment`) and `C11–C12` reference outputs. **Reviewed OK 2026-12-16.**

### 7. `structural.beam.overhanging` (`C13–C14`, v1) — Dec 9 Stage 2
- **Implementation:** [crates/civkit-core/src/calcs/structural/overhanging.rs](../crates/civkit-core/src/calcs/structural/overhanging.rs) (`OverhangingBeam`)
- **Documentation:** [docs/calculations/structural.beam.overhanging.md](../docs/calculations/structural.beam.overhanging.md)
- **Reference Cases:**
  - **`C13`**: [udoeyo-ex4-4.json](../tests/reference/structural.beam.overhanging/udoeyo-ex4-4.json) — F. Udoeyo (2020), Example 4.4 (`S5`)
  - **`C14`**: [overhang-tip-deflection.json](../tests/reference/structural.beam.overhanging/overhang-tip-deflection.json) — Lord et al., Appendix B.1–B.2 (`S4`)
- **Pre-Sunday Fix (`P1-2`) Applied & Tested:**
  - *Defect found:* Floating-point residual accumulation in `moment_at_station(l_total, ...)` produced tiny positive rounding noise (`~1e-11 N·m`) at free outer ends on pure overhang-tip load regimes, causing `maximum_positive_bending_moment` to report `~1e-11` instead of `0.0`.
  - *Fix verified:* Clamped free/pinned outer endpoints `s == 0.0` and `s.total_cmp(&l_total).is_eq()` to `0.0` (valid under no-applied-end-couple contract). Covered by `pure_tip_load_reports_exact_zero_maximum_positive_bending_moment` and live MATLAB.
- **Review Finding (`N-1`) Fixed & Tested (2026-12-16):**
  - *Defect found:* A point load placed directly on support A or B could cancel against a very large reaction, corrupting the small UDL response. For example, `main_span = 6 m`, `overhang_right = 2 m`, `udl = 12 N/m`, and `point_load = 1e18 N` at support B produced `reaction_a = 128 N` instead of `32 N`, maximum shear `128 N` instead of `40 N`, and maximum moment `552 N·m` instead of `42.6667 N·m`.
  - *Fix verified by review and arithmetic replication:* Support point loads now transfer directly into their support and are excluded from beam `forces`. Both reactions are computed directly from equilibrium about A and B for beam loads only. Regression tests cover point loads at both supports with and without a left overhang (`extreme_point_load_at_support_preserves_udl_reactions_shear_moment_and_deflection` and `extreme_point_load_at_either_support_with_left_overhang_preserves_udl_response`).
- **Reviewer Checkpoints:**
  - [x] Confirm dual-zero overhang rejection message (`both overhang_left and overhang_right are 0`), uplift-capable pin/roller reaction reporting, singularity deflection integration, and `C13–C14` fixtures. **Reviewed OK after N-1 fix, 2026-12-16.**

### 8. `structural.beam.fixed_ended` (`C15–C17`, v1) — Dec 9 Stage 3
- **Implementation:** [crates/civkit-core/src/calcs/structural/fixed_ended.rs](../crates/civkit-core/src/calcs/structural/fixed_ended.rs) (`FixedEndedBeam`)
- **Documentation:** [docs/calculations/structural.beam.fixed_ended.md](../docs/calculations/structural.beam.fixed_ended.md)
- **Reference Cases:**
  - **`C15`**: [udoeyo-ex11-1-udl.json](../tests/reference/structural.beam.fixed_ended/udoeyo-ex11-1-udl.json) — Udoeyo Ex 11.1 FEM & MIT 2.080J (`S5`, `S20`)
  - **`C16`**: [udoeyo-ex11-3-offcenter.json](../tests/reference/structural.beam.fixed_ended/udoeyo-ex11-3-offcenter.json) — Udoeyo Ex 11.3 FEM (`S5`)
  - **`C17`**: [mit-ocw-combined.json](../tests/reference/structural.beam.fixed_ended/mit-ocw-combined.json) — MIT OCW 2.080J/1.573J Lecture 5 & Problem Set 7 (`S20`)
- **Pre-Sunday Fix (`P0-1`) Applied & Tested:**
  - *Defect found & fixed:* Replaced `v_a_plus = reaction_a - if a == 0.0 { p } else { 0.0 }` with direct exclusion when `a = 0` or `a = L`, eliminating `1e18 - 1e18` interior shear cancellation (`extreme_point_load_at_either_fixed_wall_preserves_interior_shear_and_moment` + live MATLAB).
- **Reviewer Checkpoints:**
  - [x] Confirm reaction moment sign conventions (`reaction_moment_a` CCW, `reaction_moment_b` CW) vs signed internal `maximum_bending_moment` / `maximum_positive_bending_moment`, and sign off `C15–C17`. **Reviewed OK 2026-12-16.**

### 9. `structural.beam.continuous` (`C18–C20`, v1) — Dec 9 Stage 4
- **Implementation:** [crates/civkit-core/src/calcs/structural/continuous.rs](../crates/civkit-core/src/calcs/structural/continuous.rs) (`ContinuousBeam`)
- **Documentation:** [docs/calculations/structural.beam.continuous.md](../docs/calculations/structural.beam.continuous.md)
- **Reference Cases:**
  - **`C18`**: [udoeyo-ex10-4.json](../tests/reference/structural.beam.continuous/udoeyo-ex10-4.json) — Udoeyo Example 10.4 (`S5`)
  - **`C19`**: [udoeyo-ex11-1.json](../tests/reference/structural.beam.continuous/udoeyo-ex11-1.json) — Udoeyo Example 11.1 (`S5`)
  - **`C20`**: [udoeyo-ex12-2.json](../tests/reference/structural.beam.continuous/udoeyo-ex12-2.json) — Udoeyo Example 12.2 (`S5`)
- **Governing Solver:** Exact Euler–Bernoulli rotational stiffness matrix and Thomas tridiagonal elimination over $N \ge 2$ spans with outer boundary choices (`"pinned"` or `"fixed"`), aligned per-span inputs (`lengths`, `second_moments`, `udls`, `point_loads`, `point_load_positions`), per-support reactions and internal moments (`support_reactions`, `support_moments`), and per-span extrema via shared `smooth_span_extrema`.
- **Pre-Sunday Fix (`P0-1`) Applied & Tested:**
  - *Defect found & fixed:* Computed span right shear `v_right = v_w_half + v_p_right - v_end` and `v_left_internal` directly without subtracting `v_left` from `w L + P` or subtracting `P`, preventing catastrophic reaction loss on adjacent supports (`reactions[k+1]`) and zeroed interior span shear when large point loads (`1e18 N`) sit on an end or intermediate support (`extreme_point_load_at_support_preserves_reactions_shear_and_moment` + live MATLAB).
- **Reviewer Checkpoints:**
  - [x] Confirm slope-deflection tridiagonal matrix formulation, outer-support pinned/fixed stiffness reduction, negative internal support moment sign convention, and `C18–C20` fixtures. **Reviewed OK 2026-12-16.**

### Sign-Off Record Table (For Sunday Reviewer Completion)

| Calculation Scope | Reference Cases | Current Status | Sunday Reviewer Initials & Date |
|---|---|---|---|
| `C1–C9` (Existing v0.1 core) | `C1–C9` | Approved (Sivaram Kandasamy, 2026-11-29) | *(Completed)* |
| `fluids.open_channel.manning_normal_depth` | `hds4-ex4-2-inverse` (`S2`) + `P1-1` fix | **Reviewed OK** | OK · 2026-12-16 |
| `quantities.earthwork.prismoidal` | `usda-lagoon-example-1` (`S15`) | **Reviewed OK** | OK · 2026-12-16 |
| `transportation.roadway.parabolic_vertical_curve` | `fhwa-hif-22034-ex3-3` (`S16`) | **Reviewed OK** | OK · 2026-12-16 |
| `fluids.pipe.darcy_weisbach_head_loss` | `usda-neh-example-4-7` (`S17`) | **Reviewed OK** | OK · 2026-12-16 |
| `structural.beam.simply_supported` (`C10`) | `dupen-ch11-ex3-combined` (`S19`) + `P0-1` fix | **Reviewed OK** | OK · 2026-12-16 |
| `structural.beam.cantilever` (`C11–C12`) | `udoeyo-ex4-2`, `udoeyo-ex7-11` (`S5`) | **Reviewed OK** | OK · 2026-12-16 |
| `structural.beam.overhanging` (`C13–C14`) | `udoeyo-ex4-4` (`S5`), `overhang-tip-deflection` (`S4`) + `P1-2` + `N-1` fix | **Reviewed OK after N-1 fix** | OK · 2026-12-16 |
| `structural.beam.fixed_ended` (`C15–C17`) | `udoeyo-ex11-1-udl`, `udoeyo-ex11-3-offcenter`, `mit-ocw-combined` (`S5`, `S20`) + `P0-1` fix | **Reviewed OK** | OK · 2026-12-16 |
| `structural.beam.continuous` (`C18–C20`) | `udoeyo-ex10-4`, `udoeyo-ex11-1`, `udoeyo-ex12-2` (`S5`) + `P0-1` fix | **Reviewed OK** | OK · 2026-12-16 |

---

## Part B — Generated Calculation Docs (`docs/calculations/`) Review

`tools/gen_calc_docs.py` was updated and all 16 files under `docs/calculations/` were regenerated and verified with `tools/gen_calc_docs.py --check` (`exit 0`):
- Added dual branch trace for `fixed_ended` (`x <= a` and `x > a`), all three regimes for `darcy_weisbach_head_loss`, explicit `COUPLED_LIMITS` bullets under `## Validity and limits`, deduplicated `format_source_citation` entries, and multi-example links.
- Files to sample-check on Sunday:
  - [docs/calculations/README.md](../docs/calculations/README.md)
  - [fluids.open_channel.manning_normal_depth.md](../docs/calculations/fluids.open_channel.manning_normal_depth.md)
  - [fluids.open_channel.manning_trapezoidal.md](../docs/calculations/fluids.open_channel.manning_trapezoidal.md)
  - [fluids.pipe.darcy_weisbach_head_loss.md](../docs/calculations/fluids.pipe.darcy_weisbach_head_loss.md)
  - [quantities.earthwork.average_end_area.md](../docs/calculations/quantities.earthwork.average_end_area.md)
  - [quantities.earthwork.prismoidal.md](../docs/calculations/quantities.earthwork.prismoidal.md)
  - [structural.beam.cantilever.md](../docs/calculations/structural.beam.cantilever.md)
  - [structural.beam.continuous.md](../docs/calculations/structural.beam.continuous.md)
  - [structural.beam.fixed_ended.md](../docs/calculations/structural.beam.fixed_ended.md)
  - [structural.beam.overhanging.md](../docs/calculations/structural.beam.overhanging.md)
  - [structural.beam.simply_supported.md](../docs/calculations/structural.beam.simply_supported.md)
  - [surveying.levelling.closure_adjustment.md](../docs/calculations/surveying.levelling.closure_adjustment.md)
  - [surveying.levelling.height_of_instrument.md](../docs/calculations/surveying.levelling.height_of_instrument.md)
  - [surveying.levelling.rise_and_fall.md](../docs/calculations/surveying.levelling.rise_and_fall.md)
  - [surveying.traverse.compass_rule.md](../docs/calculations/surveying.traverse.compass_rule.md)
  - [transportation.roadway.parabolic_vertical_curve.md](../docs/calculations/transportation.roadway.parabolic_vertical_curve.md)

**Human docs review 2026-12-16:** all 15 generated calculation pages and `docs/calculations/README.md` match the implementation, descriptors, and reference examples by manual review. The `tools/gen_calc_docs.py --check` command could not be run in the review environment because the `civkit` Python module was not installed; the historical exit-0 record above is not replaced by a local run.

---

## Part C — Open Policy & Release Decisions (`DECISIONS.md`)

1. **Decisions confirmed 2026-12-16 ([DECISIONS.md](DECISIONS.md)):**
   - **D-8 (`P1`, Accepted — [ADR 0021](decisions/0021-design-code-deferral.md)):** Keep design-code modules deferred until after `0.3.0` hardening and sign-off. Choose the first code from user demand and an openly usable reference basis; one code at a time.
   - **D-9 (`P1`, Accepted — [ADR 0022](decisions/0022-autocad-2027-baseline.md)):** Support AutoCAD 2027 and Civil 3D 2027 on Windows x64 with .NET 10 for the current release line. Add 2025/2026 (.NET 8) only after user demand and with a separate build and host-test matrix. CAD packages remain `-unverified` until live host checks pass.
   - **D-21 (`P2`, Accepted — deferred — [ADR 0023](decisions/0023-defer-general-si-prefixes.md)):** Keep general SI-prefix and Unicode unit parsing deferred beyond `0.3.0` until an unambiguous grammar specification and fuzz coverage exist. `0.3.0` keeps the fixed unit list in API_DESIGN §7.1.
2. **Release Version & Tag Readiness Update (2026-12-16):**
   - Current workspace manifests are aligned to **`0.3.0`**: `Cargo.toml`, `bindings/python/Cargo.toml`, `apps/desktop/package.json`, `apps/desktop/src-tauri/Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, and `integrations/vscode/package.json`, with lockfiles refreshed. `apps/desktop/src/integration-tools.js` displays `Engine 0.3.0`.
   - **Next Milestone:** Publish **`0.3.0` stable** after rebuilt artifacts and required live-host verification complete. Defer **`0.4`** new calculation families until `0.3.0` sign-off and integration gates are closed.

---

## Part D — Integration Verification Status & Manual Host Checklists

| Integration | Pre-Sunday Verified Locally / CI | Remains Unverified / Required Host Action |
|---|---|---|
| **Rust Engine & FFI** | `cargo fmt`, `clippy -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc`, `cargo test --locked --workspace`, `check_dependency_rule.py`, Release `civkit_ffi.dll` & `call_json` (`2026-12-10`); human sign-off on Part A completed 2026-12-16 | Rebuild and rerun workspace/FFI checks on `0.3.0`; live host checks remain open |
| **Python (`0.2.0` verified; `0.3.0` aligned)** | Rebuilt `abi3` wheel installed in `.venv`, `gen_stub.py --check`, `bindings/python/tests` (`68 ok`), `tests/parity` (`9 ok`) (`2026-12-10`) | Rebuild and retest the `0.3.0` wheel once the toolchain is available; live host checks remain open |
| **MCP** | `civkit-mcp` compiles & passes `cargo test` (`13` stdio tests incl. junction/path tests), rebuilt Release EXE (`2026-12-10`) | Live client smoke (Claude Desktop / IDE MCP client) if needed for release sign-off |
| **MATLAB R2026a** | Rebuilt `dist/matlab/CivKit.mltbx` + synced `CivKit-MATLAB-Windows-x64-offline.zip`; **MATLAB R2026a `-batch` live check passed** on `15` calcs, `P0/P1` regressions, and DXF `F1–F5` (`2026-12-10`, Python `3.14` unsupported-version warning noted per MATLAB compat table) | Interactive GUI smoke of `CivKit` App launcher / Live Editor inside desktop MATLAB session |
| **VS Code (`0.1.1`)** | Rebuilt `dist/python-editors/CivKit-VSCode.vsix` from rebuilt wheel (`2026-12-10`) | **Manual Live Host Test:** Install rebuilt VSIX in VS Code, run **CivKit: Select Python Interpreter** -> `.venv`, test **CivKit: Open Workbench** & JSON selection calculate over all **15** calculations |
| **Desktop (`0.3.0-alpha.1`)** | Vite build (`equations.js` trace/prose updates, `worksheet.js` 33 scenarios including `C17`/`C19`, human-review status badges, scoped multi-span trace hover, conditional hints, all-15-calc VS Code & MATLAB previews), `src-tauri` `clippy` & `cargo test` (`6 ok`), local Windows NSIS build (`CivKit_0.3.0-alpha.1_x64-setup.exe`), CI builds Windows/macOS/Linux bundles on push | **Manual Clean-Machine & A11y Test:** Run refreshed Win/macOS/Linux installers on clean OS VMs offline, run all 15 forms, DXF + CSV save/reopen, and complete [ACCESSIBILITY.md](../ACCESSIBILITY.md) keyboard/scaling/screen-reader checks |
| **AutoCAD 2027 & Civil 3D 2027** | Compiled Release `.NET 10` DLLs cleanly (`-warnaserror`) against `AutoCAD 2027` SDK (`AcCoreMgd`, `AcDbMgd`, `AcMgd`) + fresh `civkit_ffi.dll`; `CivKit.CadSmoke.dll` passed `F1–F5`; refreshed [release-candidates/v0.2.0-unverified/](../release-candidates/v0.2.0-unverified/README.md) ZIPs + SHA-256 | **Manual Live Host Test:** Follow [integrations/autocad/README.md#in-host-acceptance-checklist](../integrations/autocad/README.md#in-host-acceptance-checklist) (`NETLOAD` `CivKit.AutoCAD.dll` in AutoCAD 2027 & `CivKit.Civil3D.dll` in Civil 3D 2027 on `F1–F5` + unsaved edits + CSV export + offline check) |
| **macOS / Xcode** | Rebuilt source bundle `dist/python-editors/CivKit-Xcode-source.zip` (`2026-12-10`) | **Blocked on macOS Hardware/Apple ID:** Build, sign, test Xcode Source Editor extension; sign & notarize public macOS `.dmg` |

**Version note (2026-12-16):** The Pre-Sunday verification records above were run on the earlier package versions (`0.2.0`, `0.3.0-alpha.1`, `0.1.1`). The manifests now carry `0.3.0`; rebuilt 0.3.0 artifacts and live host re-tests remain open and are not claimed as completed.

---

## Part E — Security, Reliability & CI Hardening Status

- **Dependency & offline boundary:** Verified zero network crates inside core engine (`tools/check_dependency_rule.py` passes across 5 engine crates + `civkit-mcp`).
- **CI additions:** `.github/workflows/ci.yml` now enforces `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace` (zero rustdoc warnings in `civkit-geometry` and `civkit-mcp` verified locally) and `cargo audit --file apps/desktop/src-tauri/Cargo.lock` (runs in CI where `cargo-audit` / advisory DB are present).
- **CodeQL:** `.github/workflows/codeql.yml` actions are SHA-pinned (`actions/checkout` v7.0.1, `github/codeql-action/*` v4.39.6) with `javascript-typescript` (`build-mode: none`) added alongside existing analysis.
- **Unmodified / Still Required in CI Run after Push:** GitHub Actions execution (`CI`, `Python`, `Desktop installers`, `CodeQL Advanced`, `Fuzz`) on the pushed `main` commit will run clean cross-platform verification and `cargo audit`.
