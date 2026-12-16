# Reference Cases (Phase 0 collection)

> **Provenance:** Claude Opus 5.5 (`claude-opus-5-5`) · first drafted 2026-11-25 09:50 IST · last edited 2026-12-16. Human engineering review covers C1–C20 and the 2026-12-07 additions.

> **Status:** Task 0.8. Worked examples collected from open sources ([REFERENCE_SOURCES.md](REFERENCE_SOURCES.md)),
> each **re-derived independently** by script (Claude Opus 5.5, 2026-11-25). **Human engineering review of C1–C9: completed by Sivaram Kandasamy (2026-11-29).**
> In Phase 1 these become data files in `tests/reference/`. Only numbers and citations are recorded here (D-18).

Legend: ✅ re-derived, matches within tolerance · ⚠️ matches with a documented source issue · ❌ not usable as written

---

## C1 — Earthwork volume, average end area ✅

> **Implemented 2026-11-26** as `tests/reference/quantities.earthwork.average_end_area/wikibooks-ex1.json` (method
> `average_end_area`; the source does not say cut or fill, so the areas are entered as cut; segments 2 050, 1 525,
> 1 325 and total 4 900 m³, tolerance 0.5).

- **Source:** S1 — *Fundamentals of Transportation*, "Earthwork", Example 1 (Wikibooks, CC BY-SA).
- **Input:** level-terrain road 150 m; end areas 40, 42, 19, 34 m² at 0, 50, 100, 150 m.
- **Expected:** 2,050 + 1,525 + 1,325 = **4,900 m³**.
- **Re-derived:** 4,900.0 m³. Tolerance 0.5 m³.

## C2 — Earthwork volume, average end area + pyramid (zero end area) ✅

> **Implemented 2026-11-26** as `…/wikibooks-solution.json` with the method `pyramid_at_zero_end` requested explicitly
> (totals fill 4 087.5, cut 1 058.3, net fill 3 029.2, tolerance 0.05; the two printed pyramids 83.3 and 25, every other
> per-segment entry `null`). The exact re-derivation shows why the method must be explicit: the same data under average
> end area gives fill 4 100, cut 1 100, net 3 000 (a unit test).

- **Source:** S1 — *Fundamentals of Transportation/Earthwork/Solution* (Wikibooks, CC BY-SA).
- **Input:** stations 0+00 fill 60; 0+50 fill 50; 0+75 cut 0 / fill 25; 1+00 cut 10 / fill 5; 1+15 cut 15 / fill 0; 1+50 cut 30 (m²).
- **Expected:** fill **4,087.5 m³**, cut **1,058.3 m³**, net **3,029.2 m³** fill required. Pyramid segments: 10×25/3 = 83.3 m³, 5×15/3 = 25 m³.
- **Re-derived:** 4,087.5 / 1,058.333 / 3,029.167 m³. Tolerance 0.05 m³.
- **Note:** the pyramid volume equals the prismoidal formula with A₂ = 0, Aₘ = A₁/4 (checked: 83.333 m³), so this is a
  worked example of the **prismoidal formula's pyramid special case only**. Source inconsistency: the Problem page
  says "0+00 to 2+50", the Solution page "0+00 and 1+50"; data end at 1+50.

## C3 — Traverse: latitudes/departures, misclosure, compass (Bowditch) rule ⚠️

- **Source:** S12 — US Navy, *Engineering Aid* (NAVEDTRA 14070), ch. 7, Figs 7-12 to 7-14, pp. 7-10 – 7-11. Public domain.
- **Input (bearings, ft):** AB N 3°45′ E 584.21 · BC S 86°15′ E 720.26 · CD S 10°49′ E 212.00 ·
  DE S 32°40′ W 292.31 · EF N 43°29′ W 278.53 · FA S 57°31′ W 527.54. Perimeter 2,614.85.
- **Expected (book):**

  | Line | Lat | Dep | Lat corr | Dep corr | Adj lat | Adj dep |
  |---|---|---|---|---|---|---|
  | AB | +582.95 | +38.20 | −0.07 | −0.50 | +582.88 | +37.70 |
  | BC | −47.10 | +718.72 | −0.09 | −0.62 | −47.19 | +718.10 |
  | CD | −208.23 | +39.77 | −0.03 | −0.18 | −208.26 | +39.59 |
  | DE | −246.07 | −157.77 | −0.04 | −0.25 | −246.11 | −158.02 |
  | EF | +202.09 | −191.67 | −0.03 | −0.24 | +202.06 | −191.91 |
  | FA | −283.31 | −445.01 | −0.07 | −0.45 | −283.38 | −445.46 |
  | Σ | +0.33 | +2.24 | −0.33 | −2.24 | 0.00 | 0.00 |

  Linear misclosure 2.26 ft; ratio ≈ 1:1,157.
- **Re-derived:**
  - Compass-rule adjustment applied to the book's latitudes/departures: **all 12 adjusted values match within 0.006 ft**.
  - Latitudes/departures from bearings: 11 of 12 match within 0.011 ft.
  - **Source discrepancy:** CD departure — book 39.77, but 212.00 × sin 10°49′ (book's own table value 0.18767) = **39.79**.
    Consequently the true departure misclosure is 2.26 ft (book 2.24) and linear misclosure 2.29 ft (book 2.26).
- **Test design:** (a) adjustment test uses the book's lat/dep as inputs — exact match expected; (b) lat/dep-from-bearing
  test excludes CD departure, which is recorded as a known source erratum.
- **Implemented 2026-11-26:** (a) is a unit test in `crates/civkit-core/src/calcs/surveying.rs` (worst difference
  0.00515 ft); (b) is `tests/reference/surveying.traverse.compass_rule/navedtra-14070-fig7-12.json` (tolerance 0.01 ft;
  `null` for CD departure and CD adjusted departure; the book's misclosure figures are not asserted because they inherit
  the erratum). Exact values from an independent 70-digit re-derivation: M_N 0.3214 ft, M_E 2.2642 ft, E 2.2869 ft,
  E/P 0.00087456 (1 : 1 143); every other entry within 0.0092 ft of the book.

## C4 — Differential levelling (HI method), closure and proportional adjustment ✅

> **Implemented 2026-11-26** as `tests/reference/surveying.levelling.height_of_instrument/navedtra-14069-fig14-14.json`
> (HIs, elevations, ΣBS, ΣFS, difference; tolerance 0.0005 ft), `…closure_adjustment/…` (closure error, total length,
> adjusted TBM 16; the four unprinted adjusted values are `null`) and, as a **consistency check only** (D-20 condition 2),
> `…rise_and_fall/…`. Exact rational re-derivation: the book is reproduced to its last digit; adjusted values
> 134.84792, 132.36041, 131.00707, 131.15666, 136.44200 (the last equals the known BM 19).

- **Source:** S13 — US Navy, *Engineering Aid* (NAVEDTRA 14069), ch. 14, Fig. 14-14 and text pp. 14-13 – 14-15. Public domain.
- **Input:** BM 35 = 133.163 ft. BS / FS (ft): 6.659 / 4.971 (to 16), 4.968 / 7.452 (to 17), 4.508 / 5.857 (to 18),
  1.412 / 1.261 (to TP 1), 7.073 / 1.785 (to BM 19). Setup distances BS/FS (ft): 220/220, 250/250, 310/310, 100/100, 190/190.
  Known BM 19 = 136.442 ft.
- **Expected:** HIs 139.822, 139.819, 136.875, 132.430, 138.242; elevations 16 = 134.851, 17 = 132.367, 18 = 131.018,
  TP1 = 131.169, BM19 = 136.457. ΣBS 24.620, ΣFS 21.326, difference 3.294. Closure error +0.015 ft over 2,140 ft.
  Adjusted TBM 16 = **134.848 ft**. Permissible 0.05√(2140/5280) = 0.032 ft.
- **Re-derived:** every value matches to 0.0005 ft. Adjusted 17 and 18 (not printed in source): 132.360 and 131.007 ft.
- **Note:** rise-and-fall reduction of the same readings must give identical elevations; the same data serve both methods.

## C5 — Manning's equation, trapezoidal channel ✅

- **Source:** S2 — FHWA, *Introduction to Highway Hydraulics*, HDS-4 (June 1997, metric), §4.3, PDF pp. 50–52. Public domain.
- **Example 4.2 (primary):** B = 1.5 m, side slopes 1V:2H, n = 0.013, S = 0.002, Q = 3 m³/s. Book: y = 0.60 m gives
  Q ≈ 2.96 m³/s (A = 1.62 m², P = 4.18 m), V = Q/A = 1.85 m/s (using the target Q = 3.0).
  **Re-derived at y = 0.60 m:** A 1.620, P 4.183, Q 2.961, V 1.828. ✅
- **Example 4.1 (secondary):** B = 2 m, 1V:2H, S = 0.003, y = 0.5 m, n = 0.02. Book: P = 4.24 m, R = 0.35 m,
  V = 1.36 m/s, Q ≈ 2.0. **Re-derived:** P 4.236, R 0.3541, V 1.371, Q 2.056. The book rounds R to 0.35 before
  computing V, which accounts for the 0.8 % difference. Usable with a stated 1 % relative tolerance. Printed unit
  "m²/s" for Q is a typo (should be m³/s).
  *(An earlier note in this session wrongly called Example 4.1 an arithmetic error; the script re-derivation corrected that.)*

## C6 — Simply supported beam: UDL + midspan point load ✅

- **Source:** S5 — F. Udoeyo, *Structural Analysis*, §1.7, Example 7.2 (Engineering LibreTexts, CC BY-NC-ND).
- **Input:** L = 8 ft, w = 2 kip/ft (full span), P = 10 kip at midspan, E = 10,000 ksi, I = 1,000 in⁴.
- **Expected:** reactions 13 kips each; EIθ_A = −82.67 kip·ft² → θ_A = −0.0012 rad; EIy_C = −213.35 kip·ft³ → y_C = −0.0031 ft ≈ −0.04 in.
- **Re-derived:** 13.0; 82.667; 213.333 (book 213.35 from rounded intermediate); θ_A 0.00119 rad; y_C 0.0369 in. ✅

## C7 — Simply supported beam, UDL: midspan deflection ✅

- **Source:** S4 — J. Lord et al., *Strength of Materials* (Virginia Tech), Example 11.1 (CC BY-NC-SA).
- **Input:** L = 10 m, w = 20 kN/m, E = 200 GPa, I = 350 × 10⁶ mm⁴.
- **Expected:** y(5 m) = −37.2 mm. **Re-derived:** 37.202 mm. ✅

## C8 — Simply supported beam, UDL + off-centre point load (superposition) ✅

- **Source:** S4 — Example 11.5.
- **Input:** L = 8 m, w = 20 kN/m, F = 50 kN at a = 6 m (b = 2 m), E = 210 GPa, I = 275 × 10⁶ mm⁴; deflection at x = 4 m.
- **Expected:** UDL −18.47 mm, point load −6.35 mm, total −24.8 mm. **Re-derived:** 18.470, 6.349, 24.820 mm. ✅

## C9 — Single-setup levelling (HI) ⚠️

> **Implemented 2026-11-26** as `…height_of_instrument/navedtra-14069-p14-10.json` (backsight 11.56, erratum recorded in
> its `verification`) and, as a consistency check only, `…rise_and_fall/navedtra-14069-p14-10.json`. With the printed
> 11.65 the result would be 376.66 and 375.24, not the book's 376.57 and 375.15.

- **Source:** S13 — NAVEDTRA 14069, p. 14-10.
- **Input/Expected:** BM 365.01 ft; HI 376.57; FS 1.42 → elevation B **375.15 ft**.
- **Source discrepancy:** the text states the backsight as **11.65 ft** but computes with **11.56** (365.01 + 11.56 = 376.57).
  The case is usable with BS = 11.56 (consistent with HI and result); the erratum is recorded.

## C10 — Simply supported beam: maximum shear and moment under combined loading ✅

> **Implemented 2026-12-07** as `tests/reference/structural.beam.simply_supported/dupen-ch11-ex3-combined.json`.

- **Source:** S19 — B. Dupen, *Applied Strength of Materials for Engineering Technology* (CC BY-SA 4.0), Chapter 11, Example 3, Steps 2–5.
- **Input:** L = 12 ft; P = 6 kip at a = 4 ft; full-span w = 0.010 kip/ft.
- **Expected:** R_A = 4.06 kip, R_B = 2.06 kip, maximum absolute shear = 4.06 kip at A, maximum positive moment = 16.16 kip·ft at x = 4 ft.
- **Re-derived:** endpoint-side shears are +4.06 kip at A and −2.06 kip at B; M(4 ft) = 4.06(4) − 0.010(4²)/2 = 16.16 kip·ft. The source's shear jump at x = 4 ft changes from +4.02 to −1.98 kip, locating the maximum moment there. Tolerances are half a unit in the final printed decimal place.

## C11 — Cantilever beam: tip point load deflection, slope, and fixed reactions ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.cantilever/udoeyo-ex7-11.json`.

- **Source:** S5 — F. Udoeyo, *Structural Analysis* (CC BY-NC-ND 4.0), §1.7 (Conjugate Beam Method), Example 7.11.
- **Input:** L = 12 ft; P = 3 kip at free end a = 12 ft; E = 29,000 ksi; I = 280 in⁴; x = 12 ft.
- **Expected:** R_A = 3 kip, holding moment M_A = 36 kip·ft (internal hogging M_max = −36 kip·ft), maximum shear = 3 kip, free-end deflection = −0.37 in, free-end slope magnitude 0.0038 rad (signed −0.0038 rad in fixed-left coordinates).
- **Re-derived:** `EI = 29 000 ksi × 280 in⁴ = 8 120 000 kip·in²`; `y(L) = −PL³/(3EI) = −0.36773 in` (book prints `-0.37 in`); `θ_free = −PL²/(2EI) = −0.0038305 rad` (book prints magnitude `0.0038 rad`). Tolerances equal half a unit in the last printed digit.

## C12 — Cantilever beam: full-span UDL fixed-end reactions, shear, and hogging moment ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.cantilever/udoeyo-ex4-2.json`.

- **Source:** S5 — F. Udoeyo, *Structural Analysis* (CC BY-NC-ND 4.0), §1.4 (Internal Forces in Beams and Frames), Example 4.2.
- **Input:** L = 5 m; full-span UDL w = 20 kN/m (with nominal E = 200 GPa, I = 10⁸ mm⁴, x = 5 m for deflection schema completeness; statics-only outputs asserted).
- **Expected:** R_A = 100 kN, holding moment M_A = 250 kN·m, maximum absolute shear = 100 kN at x = 0, maximum signed hogging moment = −250 kN·m at x = 0.
- **Re-derived:** `R_A = wL = 20 × 5 = 100 kN`; `M_A = wL²/2 = 20 × 25 / 2 = 250 kN·m`; internal bending moment `M(0) = −250 kN·m`. Tolerances match the printed integer precision (`±0.5`).

---

## C13 — Overhanging beam: UDL, interior point load, and tip load (Udoeyo Example 4.4) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.overhanging/udoeyo-ex4-4.json`.

- **Source:** S5 — F. Udoeyo, *Structural Analysis*, §1.4, Example 4.4. CC BY-NC-ND 4.0 (numbers only are used).
- **Input:** `main_span = 6 ft`; `overhang_right = 2 ft`; `udl = 8 kip/ft`; `point_load = 14 kip` at `3 ft`; `overhang_right_point_load = 10 kip`; `E = 29,000 ksi`, `I = 800 in⁴`, `x = 6 ft`.
- **Printed/verified values:** `R_A = 25 kip`, `R_B = 63 kip`, `deflection = 0 in` at `B`, `maximum_shear = 37 kip` at `x = 6 ft`, `maximum_positive_bending_moment = 39 kip·ft` (`x = 3 ft`), `maximum_negative_bending_moment = −36 kip·ft` (`x = 6 ft`), `maximum_bending_moment = 39 kip·ft`.

---

## C14 — Overhanging beam: tip deflection and left support uplift (StrengthBook Appendix B) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.overhanging/overhang-tip-deflection.json`.

- **Source:** S4 — J. Lord et al., *Strength of Materials*, Appendix B.1–B.2 (superposition of overhanging cantilever and main-span end rotation). CC BY-NC-SA 4.0.
- **Input:** `main_span = 6 m`; `overhang_right = 2 m`; `overhang_right_point_load = 30 kN`; `E = 200 GPa`, `I = 1.5×10⁸ mm⁴`, `x = 8 m`.
- **Re-derived:** `R_A = −10 kN` (uplift), `R_B = 40 kN`, `deflection = −10.666667 mm`, `maximum_shear = 30 kN`, `maximum_positive_bending_moment = 0 kN·m`, `maximum_negative_bending_moment = −60 kN·m` at `x = 6 m`.

---

## C15 — Fixed-ended beam: full-span UDL FEM, reactions, and midspan deflection (Udoeyo Ex 11.1 + MIT 2.080J) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.fixed_ended/udoeyo-ex11-1-udl.json`.

- **Source:** S5 — Udoeyo *Structural Analysis*, §1.11 Example 11.1 (span AB FEM step), cross-checked against S20 MIT OCW `2.080J / 1.573J` Lecture 5 eq. `(5.46a)`.
- **Input:** `span = 4 m`, `udl = 65 kN/m`, `E = 200 GPa`, `I = 1×10⁸ mm⁴`, `x = 2 m`.
- **Re-derived:** `R_A = R_B = 130 kN`, `reaction_moment_a = reaction_moment_b = 86.67 kN·m`, `deflection = −2.166667 mm`, `maximum_positive_bending_moment = 43.333333 kN·m`, `maximum_bending_moment = −86.67 kN·m` at `x = 0 m`.

---

## C16 — Fixed-ended beam: eccentric point load asymmetric FEMs and deflection (Udoeyo Ex 11.3) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.fixed_ended/udoeyo-ex11-3-offcenter.json`.

- **Source:** S5 — Udoeyo *Structural Analysis*, §1.11 Example 11.3 (span AB: `P = 250 kN`, `a = 2 m`, `b = 4 m`, `L = 6 m`).
- **Input:** `span = 6 m`, `point_load = 250 kN` at `a = 2 m`, `E = 200 GPa`, `I = 2×10⁸ mm⁴`, `x = 2 m`.
- **Printed/re-derived:** `R_A = 185.185185 kN`, `R_B = 64.814815 kN`, `reaction_moment_a = 222.22 kN·m`, `reaction_moment_b = 111.1 kN·m` (printed `111.1` vs exact `111.1111`), `deflection = −4.938272 mm`, `maximum_positive_bending_moment = 148.148148 kN·m`, `maximum_bending_moment = −222.22 kN·m` at `x = 0 m`.

---

## C17 — Fixed-ended beam: combined UDL and central point load (MIT OCW 2.080J + Udoeyo Ex 11.3) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.fixed_ended/mit-ocw-combined.json`.

- **Source:** S20 — MIT OCW `2.080J / 1.573J`, Lecture 5 eqs. `(5.46a–b)–(5.47)` & Problem Set 7 Problem 8-2 (combined with S5 Ex 11.3 span BC `P = 120 kN`, `L = 6 m`). CC BY-NC-SA 4.0.
- **Input:** `span = 6 m`, `udl = 20 kN/m`, `point_load = 120 kN` at `3 m`, `E = 200 GPa`, `I = 2×10⁸ mm⁴`, `x = 3 m`.
- **Re-derived:** `R_A = R_B = 120 kN`, `reaction_moment_a = reaction_moment_b = 150 kN·m`, `deflection = −5.0625 mm`, `maximum_positive_bending_moment = 120 kN·m`, `maximum_bending_moment = −150 kN·m` at `x = 0 m`.

---

## C18 — Continuous beam: two-span pinned-outer uniform load (Udoeyo Example 10.4) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.continuous/udoeyo-ex10-4.json`.

- **Source:** S5 — Udoeyo *Structural Analysis*, §1.10 Example 10.4. CC BY-NC-ND 4.0 (numbers only).
- **Input:** `left_support = "pinned"`, `right_support = "pinned"`, `lengths = [5, 5] m`, `I = [100e6, 100e6] mm⁴`, `udls = [20, 20] kN/m`, `point_loads = [0, 0] kN`.
- **Printed/re-derived:** `support_reactions = [37.5, 125.0, 37.5] kN`, `support_moments = [0, −62.5, 0] kN·m`, `span_maximum_shears = [62.5, 62.5] kN`, `span_maximum_positive_moments = [35.15625, 35.15625] kN·m`, `maximum_shear = 62.5 kN`, `maximum_bending_moment = −62.5 kN·m`.

---

## C19 — Continuous beam: two-span fixed-outer unequal UDLs (Udoeyo Example 11.1) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.continuous/udoeyo-ex11-1.json`.

- **Source:** S5 — Udoeyo *Structural Analysis*, §1.11 Example 11.1. CC BY-NC-ND 4.0 (numbers only).
- **Input:** `left_support = "fixed"`, `right_support = "fixed"`, `lengths = [4, 4] m`, `I = [100e6, 100e6] mm⁴`, `udls = [65, 35] kN/m`, `point_loads = [0, 0] kN`.
- **Printed/re-derived:** `support_reactions = [137.5, 200.0, 62.5] kN`, `support_moments = [−96.67, −66.67, −36.67] kN·m`, `span_maximum_shears = [137.5, 77.5] kN`, `maximum_shear = 137.5 kN`, `maximum_bending_moment = −96.67 kN·m`.

---

## C20 — Continuous beam: non-prismatic two-span UDL and point load (Udoeyo Example 12.2) ✅

> **Implemented 2026-12-09** as `tests/reference/structural.beam.continuous/udoeyo-ex12-2.json`.

- **Source:** S5 — Udoeyo *Structural Analysis*, §1.12 Example 12.2. CC BY-NC-ND 4.0 (numbers only).
- **Input:** `left_support = "pinned"`, `right_support = "pinned"`, `lengths = [3, 3] m`, `I = [150e6, 100e6] mm⁴`, `udls = [20, 0] kN/m`, `point_loads = [0, 20] kN`, `point_load_positions = [0, 1.5] m`.
- **Printed/re-derived:** `support_reactions = [24.75, 50.5, 4.75] kN`, `support_moments = [0, −15.75, 0] kN·m`, `span_maximum_shears = [35.25, 15.25] kN`, `span_maximum_positive_moments = [15.3140625, 7.13] kN·m` (printed `7.13` in Fig. 12.7d vs exact `7.125`), `maximum_shear = 35.25 kN`, `maximum_bending_moment = −15.75 kN·m`.

---

## Coverage of the 0.1 candidate list (D-7 entry rule)

| Calculation | Cases | Result |
|---|---|---|
| Earthwork volume — average end area | C1, C2 | ✅ In 0.1 |
| Earthwork volume — prismoidal (general Aₘ) | C2 (pyramid special case only); later USDA lagoon worked example | Deferred from 0.1; implemented in 0.3.0-alpha.1. The zero-end pyramid (V = AL/3) remains in 0.1 with the average-end-area module. |
| Manning's equation | C5 (two examples) | ✅ In 0.1 |
| Simply supported beam | C6–C8, C10 | ✅ Reactions, deflection, end slope, maximum absolute shear and maximum positive bending moment |
| Cantilever beam | C11–C12 | ✅ Stage 1 beam expansion (D-29, ADR 0017): fixed reactions, shear, hogging moment, free-end slope, and deflection |
| Overhanging beam | C13–C14 | ✅ Stage 2 beam expansion (D-30, ADR 0018): uplift-capable reactions, singularity deflection, hogging/sagging and signed maxima |
| Fixed-ended beam | C15–C17 | ✅ Stage 3 beam expansion (D-31, ADR 0019): fixed-end moments, reactions, closed-form deflection, shear and positive/signed moments |
| Continuous beam | C18–C20 | ✅ Stage 4 beam expansion (D-32, ADR 0020): outer boundary choices, O(N) exact tridiagonal slope-deflection, per-support/per-span lists |
| Levelling reduction | C4, C9 | ✅ In 0.1 |
| Traverse closure + compass (Bowditch) rule | C3 | ✅ In 0.1 (with documented source erratum) |
| Soil phase relationships | none | ❎ Deferred to a later release (maintainer, 2026-11-25) — no openly licensed worked example after two searches |

Second search (2026-11-25 09:56 IST) checked FHWA NHI-06-088 ch. 2 (formulas only), USACE EM 1110-2-1906 App. II
(blank forms), NPTEL IIT Guwahati soil mechanics (has examples, but licence unclear) and Sivakugan 1998 notes
(has examples, no licence). None qualifies under D-18. See REFERENCE_SOURCES.md §3.

**Human engineering review of C1–C9:** completed by Sivaram Kandasamy (2026-11-29).
**Human engineering review of the 2026-12-07 calculation expansion** (`manning_normal_depth`, `prismoidal`, `parabolic_vertical_curve`, `darcy_weisbach_head_loss`, C10 beam maxima) **and 2026-12-09 Stages 1–4 beam expansion** (`C11–C20`): **reviewed OK on 2026-12-16**. The overhanging support-load numerical cancellation defect (`N-1`) was fixed in the same review, with regression tests.

**Review-record update attribution:** GPT-6 Luna, under supervision of Sivaram Kandasamy, 2026-11-29 19:43 IST.

## Source issues found (to report upstream where possible)

| Source | Issue |
|---|---|
| NAVEDTRA 14070 Fig 7-13 | CD departure 39.77; should be 39.79 (212.00 × 0.18767) |
| NAVEDTRA 14069 p. 14-10 | Backsight printed 11.65; arithmetic uses 11.56 |
| FHWA HDS-4 (1997) Ex 4.1 | R rounded to 0.35 before use (V 1.36 vs 1.37); discharge unit printed m²/s |
| Wikibooks Earthwork Problem page | Station range 2+50 vs 1+50 on Solution page |
| Kouretzis, Appendix A | ρw "≈ 10 Mg/m³" — should be ≈ 1 Mg/m³ |
| Lord et al. (S4) Example 7.2 | Maximum moment printed as 50.4 kip·ft at C (x = 6 ft); zero shear is at x = 5.1 ft, where M = 52.02 kip·ft |
| Udoeyo (S5) Ex 11.3, Ex 12.1, Ex 12.2 | Ex 11.3 prints FEM_BA = 111.1 for 111.1111; Ex 12.2 Fig. 12.7d prints 7.13 for 7.125; Ex 12.1 hand 1-cycle rounded DF (`0.06/36.12/-36.12/53.94`) differs slightly from exact (`0/36/-36/54`) |
