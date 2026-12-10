// Provenance: Claude Opus 5.5 (claude-opus-5-5) · first drafted 2026-11-25 19:15 IST · last edited 2026-12-10 18:55 IST by Google Gemini (runtime model ID unavailable).

//! Structural calculations (`structural.beam.*`).
//!
//! - `structural.beam.simply_supported` — a prismatic, simply supported beam carrying a full-span uniformly
//!   distributed load and one point load. Returns support reactions, deflection at a requested point, end slope θ_A,
//!   maximum absolute shear, and maximum positive (sagging) bending moment with their stations.
//! - `structural.beam.cantilever` — a prismatic cantilever beam fixed at A (`x = 0`) and free at B (`x = L`) carrying
//!   a full-span uniformly distributed load and one point load. Returns fixed-end reactions, deflection at a
//!   requested point, free-end slope θ_B, maximum absolute shear, and signed bending moment at the station of
//!   greatest absolute magnitude.
//! - `structural.beam.overhanging` — a prismatic beam on supports A and B with optional left/right overhangs carrying
//!   a full-beam UDL, an optional point load anywhere on the beam, and optional tip loads at the overhanging ends.
//! - `structural.beam.fixed_ended` — a prismatic single-span beam fixed at both ends A and B carrying a full-span
//!   UDL and one point load.
//! - `structural.beam.continuous` — an Euler–Bernoulli continuous multi-span beam with per-span lengths, second
//!   moments, UDLs, and point loads, and pinned or fixed outer supports.

mod continuous;
mod fixed_ended;
mod overhanging;

pub use continuous::ContinuousBeam;
pub use fixed_ended::FixedEndedBeam;
pub use overhanging::OverhangingBeam;

use crate::{
    CalcError, Calculation, Context, Descriptor, ErrorCode, InputSpec, Inputs, OutputSpec, Outputs,
    Range,
};
use civkit_units::Dimension;
use std::sync::LazyLock;

pub(super) const LENGTH: Dimension = Dimension::LENGTH;
pub(super) const FORCE: Dimension = Dimension::new(1, 1, -2, 0);
pub(super) const FORCE_PER_LENGTH: Dimension = Dimension::new(0, 1, -2, 0);
pub(super) const MOMENT: Dimension = Dimension::new(2, 1, -2, 0);
pub(super) const PRESSURE: Dimension = Dimension::new(-1, 1, -2, 0);
pub(super) const SECOND_MOMENT: Dimension = Dimension::new(4, 0, 0, 0);

pub(super) struct In<'a> {
    pub(super) name: &'a str,
    pub(super) description: &'a str,
    pub(super) dimension: Dimension,
    pub(super) si: &'a str,
    pub(super) display: &'a str,
    pub(super) required: bool,
    pub(super) default: Option<f64>,
    pub(super) domain: Range,
}

pub(super) fn input(i: In<'_>) -> InputSpec {
    InputSpec {
        name: i.name.into(),
        description: i.description.into(),
        dimension: i.dimension,
        si_unit: Some(i.si.into()),
        display_unit: Some(i.display.into()),
        required: i.required,
        default: i.default,
        accepts_bearing: false,
        domain: i.domain,
        ..Default::default() // scalar input: no list, group or choices (D-23)
    }
}

pub(super) fn output(
    name: &str,
    description: &str,
    dimension: Dimension,
    si: &str,
    display: &str,
) -> OutputSpec {
    OutputSpec {
        name: name.into(),
        description: description.into(),
        dimension,
        si_unit: Some(si.into()),
        display_unit: Some(display.into()),
        ..Default::default() // scalar output (D-23)
    }
}

/// Shared single-span beam inputs (span, full-span UDL, one point load, EI, and station x).
pub(super) fn beam_inputs(span_description: &str, support_label: &str) -> Vec<InputSpec> {
    vec![
        input(In {
            name: "span",
            description: span_description,
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        input(In {
            name: "udl",
            description: "Uniformly distributed load w over the full span, acting downward",
            dimension: FORCE_PER_LENGTH,
            si: "N/m",
            display: "kN/m",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "point_load",
            description: "Point load P, acting downward",
            dimension: FORCE,
            si: "N",
            display: "kN",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "point_load_position",
            description: &format!(
                "Distance a of the point load from {support_label}, 0 ≤ a ≤ L; required when point_load > 0"
            ),
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: false,
            default: None,
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "elastic_modulus",
            description: "Modulus of elasticity E",
            dimension: PRESSURE,
            si: "Pa",
            display: "GPa",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        input(In {
            name: "second_moment",
            description: "Second moment of area I about the bending axis",
            dimension: SECOND_MOMENT,
            si: "m^4",
            display: "mm^4",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        input(In {
            name: "position",
            description: &format!(
                "Distance x from {support_label} at which the deflection is wanted, 0 ≤ x ≤ L"
            ),
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: true,
            default: None,
            domain: Range::at_least(0.0),
        }),
    ]
}

/// Simply supported beam: UDL over the full span plus one point load.
#[derive(Debug, Default)]
pub struct SimplySupportedBeam;

/// Cantilever beam: fixed support at A (x = 0) and free end at B (x = L).
#[derive(Debug, Default)]
pub struct CantileverBeam;

static BEAM: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "structural.beam.simply_supported".into(),
    version: 1,
    title: "Simply supported beam: reactions, shear, moment and deflection".into(),
    summary: "A prismatic beam on a pin and a roller, span L, carrying a uniformly distributed load w over the \
              full span and a point load P at distance a from the left support A. Returns both support reactions, \
              the deflection at a requested distance x from A, and the slope at A. Loads act downward; deflection \
              and slope are measured upward and counter-clockwise, so a downward load gives negative values, as in \
              the cited sources. Maximum shear is reported as an absolute magnitude at one of its controlling \
              support-side stations; a tie is reported at A. Maximum bending moment is the positive sagging maximum, \
              and its leftmost station is reported if multiple stations tie."
        .into(),
    inputs: beam_inputs("Span L between the supports", "support A"),
    outputs: vec![
        output("reaction_a", "Vertical reaction at A (left), upward positive", FORCE, "N", "kN"),
        output("reaction_b", "Vertical reaction at B (right), upward positive", FORCE, "N", "kN"),
        output(
            "deflection",
            "Deflection at x, upward positive (downward deflection is negative)",
            LENGTH,
            "m",
            "mm",
        ),
        output(
            "end_slope_a",
            "Slope θ_A of the deflected shape at A, counter-clockwise positive",
            Dimension::ANGLE,
            "rad",
            "rad",
        ),
        output(
            "maximum_shear",
            "Maximum absolute internal shear force over the span",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "maximum_shear_position",
            "Station of one support-side maximum absolute shear; A is reported for a tie",
            LENGTH,
            "m",
            "m",
        ),
        output(
            "maximum_bending_moment",
            "Maximum positive (sagging) internal bending moment over the span",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_bending_moment_position",
            "Station of the maximum positive bending moment; the leftmost station is reported for a tie",
            LENGTH,
            "m",
            "m",
        ),
    ],
    references: vec![
        "F. Udoeyo, Structural Analysis (Temple University, 2020), §1.7, Example 7.2: reactions, slope at A and \
         midspan deflection of a beam under a UDL and a midspan point load. CC BY-NC-ND 4.0."
            .into(),
        "B. Dupen, Applied Strength of Materials for Engineering Technology (v.7, revised 2015), Chapter 11, \
         Example 3, Step 5: combined point load and full-span beam weight, reactions, shear values, and maximum \
         bending moment. CC BY-SA 4.0."
            .into(),
        "J. Lord et al., Strength of Materials (Virginia Tech), Examples 11.1 and 11.5: deflection under a UDL and, \
         by superposition, an off-centre point load. CC BY-NC-SA 4.0."
            .into(),
    ],
    assumptions: vec![
        "Euler–Bernoulli beam theory: small deflections, plane sections remain plane, shear deformation ignored."
            .into(),
        "Linear elastic, prismatic beam: E and I are constant along the span; self-weight is included only if it \
         is part of w."
            .into(),
        "Simple supports (pin at A, roller at B) at the beam ends; loads act vertically downward.".into(),
        "The UDL and the point load are combined by superposition.".into(),
        super::NO_VALIDITY_RANGE.into(),
    ],
    validity: Vec::new(),
    examples: vec![
        "tests/reference/structural.beam.simply_supported/dupen-ch11-ex3-combined.json".into(),
        "tests/reference/structural.beam.simply_supported/udoeyo-ex7-2.json".into(),
        "tests/reference/structural.beam.simply_supported/lord-ex11-1.json".into(),
        "tests/reference/structural.beam.simply_supported/lord-ex11-5.json".into(),
    ],
    ..Default::default() // no list groups (D-23)
}
});

/// Divide by a positive multiple of EI without losing a finite result when its product overflows.
pub(super) fn divide_by_rigidity(numerator: f64, scale: f64, ei: f64) -> f64 {
    let denominator = scale * ei;
    if denominator.is_finite() {
        numerator / denominator
    } else {
        (numerator / scale) / ei
    }
}

/// Positive sagging moment at x for a full-span UDL and one downward point load.
fn moment_at(x: f64, l: f64, w: f64, p: f64, a: f64) -> f64 {
    let udl = 0.5 * w * x * (l - x);
    let point = if p == 0.0 {
        0.0
    } else if x <= a {
        p * ((l - a) / l) * x
    } else {
        p * (a / l) * (l - x)
    };
    udl + point
}

/// Check all ends, the point-load station and any zero-shear station in each smooth span segment.
fn maximum_bending_moment(l: f64, w: f64, p: f64, a: f64) -> (f64, f64) {
    let mut candidates = vec![0.0, l];
    if p > 0.0 && a > 0.0 && a < l {
        candidates.push(a);
    }
    if w > 0.0 {
        let r_w = 0.5 * w * l;
        if a > 0.0 {
            let r_p_left = if p == 0.0 || a >= l {
                0.0
            } else {
                p * ((l - a) / l)
            };
            let left_root = (r_w + r_p_left) / w;
            if left_root.is_finite() && left_root >= 0.0 && left_root <= a {
                candidates.push(left_root);
            }
        }
        if a < l {
            // Compute R_w - P_right directly rather than (R_w + P_left) - P to avoid cancellation when a is 0.
            let r_p_right = if p == 0.0 || a == 0.0 {
                0.0
            } else {
                p * (a / l)
            };
            let right_root = (r_w - r_p_right) / w;
            if right_root.is_finite() && right_root >= a && right_root <= l {
                candidates.push(right_root);
            }
        }
    }
    candidates.sort_by(f64::total_cmp);
    candidates.dedup_by(|left, right| left.total_cmp(right).is_eq());

    let mut best_x = candidates[0];
    let mut best_m = moment_at(best_x, l, w, p, a);
    for x in candidates.into_iter().skip(1) {
        let m = moment_at(x, l, w, p, a);
        if m > best_m {
            best_x = x;
            best_m = m;
        }
    }
    (best_m, best_x)
}

static CANTILEVER_BEAM: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "structural.beam.cantilever".into(),
    version: 1,
    title: "Cantilever beam: fixed-end reactions, shear, moment and deflection".into(),
    summary: "A prismatic cantilever beam fixed at A (x = 0) and free at B (x = L), carrying a uniformly \
              distributed load w over the full span and a point load P at distance a from the fixed support A. \
              Returns the vertical and resisting-moment reactions at A, the deflection at a requested distance x from \
              A, and the slope at the free end B. Loads act downward; deflection and slope are measured upward and \
              counter-clockwise, so downward loads give negative values. Maximum shear is reported as an absolute \
              magnitude at A (x = 0). Maximum bending moment is reported as the signed internal moment at the \
              station of greatest absolute magnitude (negative/hogging at A under downward loads)."
        .into(),
    inputs: beam_inputs(
        "Length L from fixed support A (x = 0) to free end B (x = L)",
        "fixed support A",
    ),
    outputs: vec![
        output(
            "reaction_a",
            "Vertical reaction at fixed support A (x = 0), upward positive",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "reaction_moment_a",
            "Counter-clockwise holding moment reaction at fixed support A (x = 0)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "deflection",
            "Deflection at x, upward positive (downward deflection is negative)",
            LENGTH,
            "m",
            "mm",
        ),
        output(
            "free_end_slope",
            "Slope θ_B of the deflected shape at free end B (x = L), counter-clockwise positive",
            Dimension::ANGLE,
            "rad",
            "rad",
        ),
        output(
            "maximum_shear",
            "Maximum absolute internal shear force over the span",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "maximum_shear_position",
            "Station of maximum absolute internal shear force; fixed support A (x = 0) is reported",
            LENGTH,
            "m",
            "m",
        ),
        output(
            "maximum_bending_moment",
            "Signed internal bending moment at the station of greatest absolute magnitude (hogging is negative)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_bending_moment_position",
            "Station of maximum absolute internal bending moment; fixed support A (x = 0) is reported",
            LENGTH,
            "m",
            "m",
        ),
    ],
    references: vec![
        "F. Udoeyo, Structural Analysis (Temple University, 2020), §1.4 Example 4.2 and §1.7 Example 7.11: \
         fixed-end reactions, internal shear, hogging moment, free-end slope, and deflection of a cantilever beam. \
         CC BY-NC-ND 4.0."
            .into(),
        "J. Lord et al., Strength of Materials (Virginia Tech), Appendix B.2: closed-form slope and elastic-curve \
         equations for cantilever beams under a full-span UDL and concentrated loads. CC BY-NC-SA 4.0."
            .into(),
    ],
    assumptions: vec![
        "Euler–Bernoulli beam theory: small deflections, plane sections remain plane, shear deformation ignored."
            .into(),
        "Linear elastic, prismatic beam: E and I are constant along the span; self-weight is included only if \
         it is part of w."
            .into(),
        "Fixed support at A (x = 0: zero deflection and zero slope) and free end at B (x = L); loads act vertically \
         downward."
            .into(),
        "The UDL and the point load are combined by superposition.".into(),
        super::NO_VALIDITY_RANGE.into(),
    ],
    validity: Vec::new(),
    examples: vec![
        "tests/reference/structural.beam.cantilever/udoeyo-ex7-11.json".into(),
        "tests/reference/structural.beam.cantilever/udoeyo-ex4-2.json".into(),
    ],
    ..Default::default() // no list groups (D-23)
}
});

/// Validated SI beam parameters shared across single-span beam calculations.
pub(super) struct BeamParams {
    pub(super) l: f64,
    pub(super) w: f64,
    pub(super) p: f64,
    pub(super) a: f64,
    pub(super) ei: f64,
    pub(super) x: f64,
}

/// Normalize `-0.0` to `+0.0` so boundary and zero-load outputs remain sign-clean.
pub(super) fn clean_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Parse optional `point_load_position` and verify bounds `0 ≤ a ≤ limit` when required or provided.
pub(super) fn validate_point_load_position(
    inputs: &Inputs,
    p: f64,
    limit: f64,
    limit_label: &str,
    errors: &mut Vec<CalcError>,
) -> f64 {
    match inputs.get("point_load_position") {
        Some(a) if a > limit => {
            errors.push(CalcError::for_input(
                ErrorCode::OutOfDomain,
                "point_load_position",
                format!("point_load_position {a} m is beyond {limit_label} ({limit} m)"),
            ));
            a
        }
        Some(a) => a,
        None if p > 0.0 => {
            errors.push(CalcError::for_input(
                ErrorCode::MissingInput,
                "point_load_position",
                "point_load_position is required when point_load is greater than 0",
            ));
            0.0
        }
        None => 0.0,
    }
}

/// Validate and compute finite positive flexural rigidity `E·I`.
pub(super) fn validate_rigidity(
    e: f64,
    i: f64,
    list_index: Option<usize>,
) -> Result<f64, CalcError> {
    let ei = e * i;
    if !ei.is_finite() || ei <= 0.0 {
        let mut err = if let Some(k) = list_index {
            CalcError::for_input(
                ErrorCode::OutOfDomain,
                "second_moments",
                format!(
                    "span {}: flexural rigidity E·I is outside the positive numeric range of the calculation",
                    k + 1
                ),
            )
        } else {
            CalcError::new(
                ErrorCode::OutOfDomain,
                "flexural rigidity E·I is outside the positive numeric range of the calculation",
            )
        };
        err.index = list_index;
        return Err(err);
    }
    Ok(ei)
}

/// Reject non-finite intermediate/output beam values uniformly as out-of-domain.
pub(super) fn check_all_finite(values: &[f64]) -> Result<(), CalcError> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(CalcError::new(
            ErrorCode::OutOfDomain,
            "the beam reactions, deformations, maximum shear, or maximum moment are outside the numeric range of the calculation",
        ));
    }
    Ok(())
}

/// Pick the `(x, M)` station with greatest `|M|` (smallest `x` on ties), returning `(signed_M, x)`.
pub(super) fn signed_extreme_moment(samples: &[(f64, f64)]) -> (f64, f64) {
    let mut best_x = samples[0].0;
    let mut best_m = clean_zero(samples[0].1);
    for &(x, m_raw) in &samples[1..] {
        let m = clean_zero(m_raw);
        let mag = m.abs();
        let best_mag = best_m.abs();
        if mag > best_mag || ((mag - best_mag).abs() <= 0.0 && x < best_x) {
            best_x = x;
            best_m = m;
        }
    }
    (clean_zero(best_m), clean_zero(best_x))
}

/// Peak shear and bending moment summary across one prismatic span `[0, L]` with known end actions.
pub(super) struct SpanExtrema {
    pub(super) max_shear: f64,
    pub(super) max_shear_pos: f64,
    pub(super) max_pos_moment: f64,
    pub(super) moment_samples: Vec<(f64, f64)>,
}

/// Evaluate open-interior shear and moment extrema on `[0, l]` given internal `V(0+)` and end moments `M(0), M(L)`.
pub(super) fn smooth_span_extrema(
    l: f64,
    w: f64,
    p: f64,
    a: f64,
    v_start_plus: f64,
    m_start: f64,
    m_end: f64,
) -> SpanExtrema {
    let interior_point = p > 0.0 && a > 0.0 && a < l;
    let (v_max, v_pos, mut m_samples) = if interior_point {
        let v_a_minus = v_start_plus - w * a;
        let v_a_plus = v_a_minus - p;
        let v_end_minus = v_a_plus - w * (l - a);
        let shear_pts = [
            (0.0, v_start_plus),
            (a, v_a_minus),
            (a, v_a_plus),
            (l, v_end_minus),
        ];
        let mut best_vp = shear_pts[0];
        for pt in shear_pts.into_iter().skip(1) {
            if pt.1.abs() > best_vp.1.abs() {
                best_vp = pt;
            }
        }
        let m_at_a = m_start + v_start_plus * a - 0.5 * w * a * a;
        let mut ms = vec![(0.0, m_start), (a, m_at_a), (l, m_end)];
        if w > 0.0 {
            let x1 = v_start_plus / w;
            if x1.is_finite() && x1 > 0.0 && x1 < a {
                ms.push((x1, m_start + v_start_plus * x1 - 0.5 * w * x1 * x1));
            }
            let x2 = (v_start_plus - p) / w;
            if x2.is_finite() && x2 > a && x2 < l {
                ms.push((
                    x2,
                    m_start + v_start_plus * x2 - 0.5 * w * x2 * x2 - p * (x2 - a),
                ));
            }
        }
        (best_vp.1.abs(), best_vp.0, ms)
    } else {
        let v_end_minus = v_start_plus - w * l;
        let (v_max, v_pos) = if v_start_plus.abs() >= v_end_minus.abs() {
            (v_start_plus.abs(), 0.0)
        } else {
            (v_end_minus.abs(), l)
        };
        let mut ms = vec![(0.0, m_start), (l, m_end)];
        if w > 0.0 {
            let x0 = v_start_plus / w;
            if x0.is_finite() && x0 > 0.0 && x0 < l {
                ms.push((x0, m_start + v_start_plus * x0 - 0.5 * w * x0 * x0));
            }
        }
        (v_max, v_pos, ms)
    };
    m_samples.sort_by(|left, right| left.0.total_cmp(&right.0));
    let max_pos_moment = clean_zero(m_samples.iter().map(|&(_, m)| m).fold(0.0_f64, f64::max));
    SpanExtrema {
        max_shear: clean_zero(v_max),
        max_shear_pos: clean_zero(v_pos),
        max_pos_moment,
        moment_samples: m_samples,
    }
}

/// Parse and domain-check single-span beam inputs (position, conditional `a`, and positive `E·I`).
pub(super) fn parse_beam_params(inputs: &Inputs) -> Result<BeamParams, CalcError> {
    let l = inputs.require("span")?;
    let w = inputs.require("udl")?;
    let p = inputs.require("point_load")?;
    let e = inputs.require("elastic_modulus")?;
    let i = inputs.require("second_moment")?;
    let x = inputs.require("position")?;

    let mut errors = Vec::new();
    if x > l {
        errors.push(CalcError::for_input(
            ErrorCode::OutOfDomain,
            "position",
            format!("position {x} m is beyond the span of {l} m"),
        ));
    }
    // The position of the point load matters only when there is a point load.
    let a = validate_point_load_position(inputs, p, l, "the span", &mut errors);
    if let Some(first) = errors.into_iter().next() {
        // compute() returns one error; the registry has already reported every per-input problem.
        return Err(first);
    }
    let ei = validate_rigidity(e, i, None)?;
    Ok(BeamParams { l, w, p, a, ei, x })
}

impl Calculation for SimplySupportedBeam {
    fn descriptor(&self) -> &Descriptor {
        &BEAM
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let BeamParams { l, w, p, a, ei, x } = parse_beam_params(inputs)?;
        let b = l - a;
        let reaction_a = w * l / 2.0 + p * b / l;
        ctx.step("R_A = w·L/2 + P·(L − a)/L", reaction_a, Some("N"));
        let reaction_b = w * l / 2.0 + p * a / l;
        ctx.step("R_B = w·L/2 + P·a/L", reaction_b, Some("N"));
        ctx.step("EI = E·I", ei, Some("N*m^2"));

        let y_udl = if w == 0.0 {
            0.0
        } else {
            divide_by_rigidity(-w * x * (l.powi(3) - 2.0 * l * x * x + x.powi(3)), 24.0, ei)
        };
        ctx.step("y_w = −w·x·(L³ − 2L·x² + x³) / (24·EI)", y_udl, Some("m"));
        let y_point = if x <= a {
            let y = if p == 0.0 {
                0.0
            } else {
                divide_by_rigidity(-p * (b / l) * x * (l * l - b * b - x * x), 6.0, ei)
            };
            ctx.step(
                "y_P = −P·b·x·(L² − b² − x²) / (6·L·EI), x ≤ a, b = L − a",
                y,
                Some("m"),
            );
            y
        } else {
            let y = if p == 0.0 {
                0.0
            } else {
                divide_by_rigidity(
                    -p * (a / l) * (l - x) * (l * l - a * a - (l - x).powi(2)),
                    6.0,
                    ei,
                )
            };
            ctx.step(
                "y_P = −P·a·(L − x)·(L² − a² − (L − x)²) / (6·L·EI), x > a",
                y,
                Some("m"),
            );
            y
        };
        let deflection = y_udl + y_point;
        ctx.step("y = y_w + y_P", deflection, Some("m"));

        let slope_w = if w == 0.0 {
            0.0
        } else {
            divide_by_rigidity(-w * l.powi(3), 24.0, ei)
        };
        let slope_p = if p == 0.0 {
            0.0
        } else {
            divide_by_rigidity(-p * (b / l) * (l * l - b * b), 6.0, ei)
        };
        let slope = slope_w + slope_p;
        // Point loads right at a = 0 or a = L transfer straight into that support without interior shear.
        let r_w = if w == 0.0 { 0.0 } else { 0.5 * w * l };
        let interior_p = p > 0.0 && a > 0.0 && a < l;
        let shear_a = clean_zero(r_w + if interior_p { p * ((l - a) / l) } else { 0.0 });
        let shear_b = clean_zero(-(r_w + if interior_p { p * (a / l) } else { 0.0 }));
        let (maximum_shear, maximum_shear_position) = if shear_a.abs() >= shear_b.abs() {
            (shear_a.abs(), 0.0)
        } else {
            (shear_b.abs(), l)
        };
        let (maximum_bending_moment, maximum_bending_moment_position) =
            maximum_bending_moment(l, w, p, a);

        if [
            reaction_a,
            reaction_b,
            deflection,
            slope,
            shear_a,
            shear_b,
            maximum_shear,
            maximum_bending_moment,
        ]
        .into_iter()
        .any(|value| !value.is_finite())
        {
            return Err(CalcError::new(
                ErrorCode::OutOfDomain,
                "the beam reactions, deformations, maximum shear, or maximum moment are outside the numeric range of the calculation",
            ));
        }
        ctx.step(
            "θ_A = −w·L³/(24·EI) − P·b·(L² − b²)/(6·L·EI)",
            slope,
            Some("rad"),
        );
        ctx.step(
            "V_A+ = R_A − P when a = 0, otherwise R_A",
            shear_a,
            Some("N"),
        );
        ctx.step(
            "V_B− = −R_B + P when a = L, otherwise −R_B",
            shear_b,
            Some("N"),
        );
        ctx.step("|V|_max = max(|V_A+|, |V_B−|)", maximum_shear, Some("N"));
        ctx.step(
            "M_max = max M(x), with M(x) = w·x·(L−x)/2 + P·b·x/L (x ≤ a), or w·x·(L−x)/2 + P·a·(L−x)/L (x > a)",
            maximum_bending_moment,
            Some("N*m"),
        );
        ctx.step(
            "x_M = leftmost station of maximum positive bending moment",
            maximum_bending_moment_position,
            Some("m"),
        );

        Ok(Outputs::new()
            .with("reaction_a", reaction_a)
            .with("reaction_b", reaction_b)
            .with("deflection", deflection)
            .with("end_slope_a", slope)
            .with("maximum_shear", maximum_shear)
            .with("maximum_shear_position", maximum_shear_position)
            .with("maximum_bending_moment", maximum_bending_moment)
            .with(
                "maximum_bending_moment_position",
                maximum_bending_moment_position,
            ))
    }
}

impl Calculation for CantileverBeam {
    fn descriptor(&self) -> &Descriptor {
        &CANTILEVER_BEAM
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let BeamParams { l, w, p, a, ei, x } = parse_beam_params(inputs)?;

        let reaction_a = w * l + p;
        ctx.step("R_A = w·L + P", reaction_a, Some("N"));
        let moment_w = if w == 0.0 { 0.0 } else { 0.5 * w * l * l };
        let moment_p = if p == 0.0 || a == 0.0 { 0.0 } else { p * a };
        let reaction_moment_a = moment_w + moment_p;
        ctx.step("M_A = w·L²/2 + P·a", reaction_moment_a, Some("N*m"));
        ctx.step("EI = E·I", ei, Some("N*m^2"));

        let y_udl = if w == 0.0 {
            0.0
        } else {
            clean_zero(divide_by_rigidity(
                -w * x * x * (x * x - 4.0 * l * x + 6.0 * l * l),
                24.0,
                ei,
            ))
        };
        ctx.step("y_w = −w·x²·(x² − 4L·x + 6L²) / (24·EI)", y_udl, Some("m"));

        let y_point = if x <= a {
            let y = if p == 0.0 || a == 0.0 || x == 0.0 {
                0.0
            } else {
                clean_zero(divide_by_rigidity(-p * x * x * (3.0 * a - x), 6.0, ei))
            };
            ctx.step("y_P = −P·x²·(3a − x) / (6·EI), x ≤ a", y, Some("m"));
            y
        } else {
            let y = if p == 0.0 || a == 0.0 {
                0.0
            } else {
                clean_zero(divide_by_rigidity(-p * a * a * (3.0 * x - a), 6.0, ei))
            };
            ctx.step("y_P = −P·a²·(3x − a) / (6·EI), x > a", y, Some("m"));
            y
        };

        let deflection = clean_zero(y_udl + y_point);
        ctx.step("y = y_w + y_P", deflection, Some("m"));

        let slope_w = if w == 0.0 {
            0.0
        } else {
            divide_by_rigidity(-w * l.powi(3), 6.0, ei)
        };
        let slope_p = if p == 0.0 || a == 0.0 {
            0.0
        } else {
            divide_by_rigidity(-p * a * a, 2.0, ei)
        };
        let free_end_slope = clean_zero(slope_w + slope_p);

        // Point load directly at fixed end A transfers into the wall without inducing internal shear.
        let shear_a = w * l + if a == 0.0 { 0.0 } else { p };
        let maximum_shear = shear_a.abs();
        let maximum_shear_position = 0.0;
        let maximum_bending_moment = clean_zero(-reaction_moment_a);
        let maximum_bending_moment_position = 0.0;

        if [
            reaction_a,
            reaction_moment_a,
            deflection,
            free_end_slope,
            shear_a,
            maximum_shear,
            maximum_bending_moment,
        ]
        .into_iter()
        .any(|value| !value.is_finite())
        {
            return Err(CalcError::new(
                ErrorCode::OutOfDomain,
                "the beam reactions, deformations, maximum shear, or maximum moment are outside the numeric range of the calculation",
            ));
        }

        ctx.step(
            "θ_B = −(w·L³/(6·EI) + P·a²/(2·EI))",
            free_end_slope,
            Some("rad"),
        );
        ctx.step(
            "V_A+ = R_A − P when a = 0, otherwise R_A",
            shear_a,
            Some("N"),
        );
        ctx.step("|V|_max = |V_A+|", maximum_shear, Some("N"));
        ctx.step(
            "M_max = −(w·L²/2 + P·a)",
            maximum_bending_moment,
            Some("N*m"),
        );
        ctx.step("x_M = 0", maximum_bending_moment_position, Some("m"));

        Ok(Outputs::new()
            .with("reaction_a", reaction_a)
            .with("reaction_moment_a", reaction_moment_a)
            .with("deflection", deflection)
            .with("free_end_slope", free_end_slope)
            .with("maximum_shear", maximum_shear)
            .with("maximum_shear_position", maximum_shear_position)
            .with("maximum_bending_moment", maximum_bending_moment)
            .with(
                "maximum_bending_moment_position",
                maximum_bending_moment_position,
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InputValue, Registry, Request};

    fn call(inputs: &[(&str, f64, &str)]) -> Result<crate::Response, crate::ErrorEnvelope> {
        let mut r = Registry::new();
        r.register(Box::new(SimplySupportedBeam))
            .expect("valid descriptor");
        r.call(&Request {
            id: "structural.beam.simply_supported".into(),
            version: Some(1),
            inputs: inputs
                .iter()
                .map(|(k, v, u)| {
                    let value = InputValue {
                        unit: Some((*u).to_owned()),
                        ..InputValue::number(*v)
                    };
                    ((*k).to_owned(), value)
                })
                .collect(),
            output_units: [
                ("reaction_a", "N"),
                ("reaction_b", "N"),
                ("deflection", "m"),
                ("end_slope_a", "rad"),
                ("maximum_shear", "N"),
                ("maximum_shear_position", "m"),
                ("maximum_bending_moment", "N*m"),
                ("maximum_bending_moment_position", "m"),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        })
    }

    /// L = 4 m, E·I = 1e6 N·m² (E = 1 Pa would be unrealistic; use 1e10 Pa and 1e-4 m^4).
    fn beam(extra: &[(&'static str, f64, &'static str)]) -> Vec<(&'static str, f64, &'static str)> {
        let mut v = vec![
            ("span", 4.0, "m"),
            ("elastic_modulus", 1e10, "Pa"),
            ("second_moment", 1e-4, "m^4"),
        ];
        v.extend_from_slice(extra);
        v
    }

    fn value(r: &crate::Response, name: &str) -> f64 {
        r.outputs[name].value.as_scalar().expect("scalar output")
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-12 * b.abs().max(1e-30), "{a} vs {b}");
    }

    #[test]
    fn udl_closed_forms() {
        // Midspan deflection 5wL⁴/(384EI), end slope wL³/(24EI), reactions wL/2.
        let (w, l, ei): (f64, f64, f64) = (1000.0, 4.0, 1e6);
        let r = call(&beam(&[("udl", w, "N/m"), ("position", 2.0, "m")])).expect("udl");
        close(value(&r, "reaction_a"), w * l / 2.0);
        close(value(&r, "reaction_b"), w * l / 2.0);
        close(value(&r, "deflection"), -5.0 * w * l.powi(4) / (384.0 * ei));
        close(value(&r, "end_slope_a"), -w * l.powi(3) / (24.0 * ei));
        close(value(&r, "maximum_shear"), w * l / 2.0);
        close(value(&r, "maximum_shear_position"), 0.0);
        close(value(&r, "maximum_bending_moment"), w * l.powi(2) / 8.0);
        close(value(&r, "maximum_bending_moment_position"), l / 2.0);
    }

    #[test]
    fn midspan_point_load_closed_forms() {
        // PL³/(48EI) at midspan, PL²/(16EI) at the ends.
        let (p, l, ei): (f64, f64, f64) = (1000.0, 4.0, 1e6);
        let r = call(&beam(&[
            ("point_load", p, "N"),
            ("point_load_position", 2.0, "m"),
            ("position", 2.0, "m"),
        ]))
        .expect("point load");
        close(value(&r, "deflection"), -p * l.powi(3) / (48.0 * ei));
        close(value(&r, "end_slope_a"), -p * l * l / (16.0 * ei));
        close(value(&r, "maximum_shear"), p / 2.0);
        close(value(&r, "maximum_shear_position"), 0.0);
        close(value(&r, "maximum_bending_moment"), p * l / 4.0);
        close(value(&r, "maximum_bending_moment_position"), l / 2.0);
    }

    #[test]
    fn combined_load_can_peak_before_the_point_load() {
        let r = call(&beam(&[
            ("udl", 1000.0, "N/m"),
            ("point_load", 100.0, "N"),
            ("point_load_position", 3.0, "m"),
            ("position", 2.0, "m"),
        ]))
        .expect("combined load");
        // The left-segment shear root is x = R_A/w = 2.025 m, before the point load.
        close(value(&r, "maximum_bending_moment_position"), 2.025);
        close(value(&r, "maximum_bending_moment"), 2050.3125);
    }

    #[test]
    fn deflection_is_zero_at_the_supports_and_continuous_under_the_load() {
        let loads = [
            ("udl", 500.0, "N/m"),
            ("point_load", 800.0, "N"),
            ("point_load_position", 1.0, "m"),
        ];
        for x in [0.0, 4.0] {
            let mut i = beam(&loads);
            i.push(("position", x, "m"));
            let r = call(&i).expect("support");
            assert!(value(&r, "deflection").abs() <= 1e-18, "x = {x}");
        }
        // Both branches agree at x = a.
        let mut i = beam(&loads);
        i.push(("position", 1.0, "m"));
        let at = value(&call(&i).expect("at a"), "deflection");
        let mut j = beam(&loads);
        j.push(("position", 1.0 + 1e-12, "m"));
        let past = value(&call(&j).expect("past a"), "deflection");
        assert!((at - past).abs() <= 1e-12 * at.abs());
    }

    #[test]
    fn unrepresentable_rigidity_and_deformation_return_domain_errors() {
        for (e, i) in [(1e200, 1e200), (1e-200, 1e-200)] {
            let error = call(&[
                ("span", 4.0, "m"),
                ("udl", 1.0, "N/m"),
                ("elastic_modulus", e, "Pa"),
                ("second_moment", i, "m^4"),
                ("position", 2.0, "m"),
            ])
            .expect_err("beam stiffness is outside the computation range");
            assert_eq!(error.0[0].code, ErrorCode::OutOfDomain);
        }
        let error = call(&[
            ("span", 1e105, "m"),
            ("udl", 1.0, "N/m"),
            ("elastic_modulus", 1.0, "Pa"),
            ("second_moment", 1.0, "m^4"),
            ("position", 1.0, "m"),
        ])
        .expect_err("beam deformation is outside the computation range");
        assert_eq!(error.0[0].code, ErrorCode::OutOfDomain);
    }

    #[test]
    fn a_stiff_beam_retains_finite_subnormal_deformation() {
        fn check_subnormal(actual: f64, expected: f64) {
            assert!(
                actual.is_subnormal() && actual.is_sign_negative(),
                "{actual:e}"
            );
            assert!(
                (actual / expected - 1.0).abs() < 1e-12,
                "{actual:e} vs {expected:e}"
            );
        }

        let udl = call(&[
            ("span", 1.0, "m"),
            ("udl", 1.0, "N/m"),
            ("elastic_modulus", 1e307, "Pa"),
            ("second_moment", 1.0, "m^4"),
            ("position", 0.5, "m"),
        ])
        .expect("the UDL response is representable");
        close(value(&udl, "reaction_a"), 0.5);
        close(value(&udl, "reaction_b"), 0.5);
        check_subnormal(value(&udl, "deflection"), (-5.0 / 384.0) / 1e307);
        check_subnormal(value(&udl, "end_slope_a"), (-1.0 / 24.0) / 1e307);

        // A centred point load gives equal deflections to its left and right.
        for x in [1.0, 3.0] {
            let point = call(&[
                ("span", 4.0, "m"),
                ("point_load", 1.0, "N"),
                ("point_load_position", 2.0, "m"),
                ("elastic_modulus", 1e308, "Pa"),
                ("second_moment", 1.0, "m^4"),
                ("position", x, "m"),
            ])
            .expect("the point-load response is representable");
            close(value(&point, "reaction_a"), 0.5);
            close(value(&point, "reaction_b"), 0.5);
            check_subnormal(value(&point, "deflection"), (-11.0 / 12.0) / 1e308);
            check_subnormal(value(&point, "end_slope_a"), -1e-308);
        }
    }

    #[test]
    fn unloaded_beam_skips_unused_terms_outside_the_numeric_range() {
        let response = call(&[
            ("span", 1e105, "m"),
            ("elastic_modulus", 1.0, "Pa"),
            ("second_moment", 1.0, "m^4"),
            ("position", 1.0, "m"),
        ])
        .expect("zero loads");
        close(value(&response, "deflection"), 0.0);
        close(value(&response, "end_slope_a"), 0.0);
    }

    #[test]
    fn mirror_symmetry() {
        // A load at a seen from B is a load at L − a: R_A and R_B swap, deflections mirror.
        let left = call(&beam(&[
            ("point_load", 1000.0, "N"),
            ("point_load_position", 1.0, "m"),
            ("position", 1.5, "m"),
        ]))
        .expect("left");
        let right = call(&beam(&[
            ("point_load", 1000.0, "N"),
            ("point_load_position", 3.0, "m"),
            ("position", 2.5, "m"),
        ]))
        .expect("right");
        close(value(&left, "reaction_a"), value(&right, "reaction_b"));
        close(value(&left, "deflection"), value(&right, "deflection"));
        close(
            value(&left, "maximum_shear"),
            value(&right, "maximum_shear"),
        );
        close(
            value(&left, "maximum_bending_moment"),
            value(&right, "maximum_bending_moment"),
        );
        close(
            value(&left, "maximum_bending_moment_position"),
            4.0 - value(&right, "maximum_bending_moment_position"),
        );
    }

    #[test]
    fn load_on_a_support_goes_straight_into_it() {
        let r = call(&beam(&[
            ("point_load", 1000.0, "N"),
            ("point_load_position", 0.0, "m"),
            ("position", 2.0, "m"),
        ]))
        .expect("at support");
        close(value(&r, "reaction_a"), 1000.0);
        assert!(value(&r, "reaction_b").abs() <= 1e-12);
        assert!(value(&r, "deflection").abs() <= 1e-18);
        close(value(&r, "maximum_shear"), 0.0);
        close(value(&r, "maximum_bending_moment"), 0.0);

        let r = call(&beam(&[
            ("point_load", 1000.0, "N"),
            ("point_load_position", 4.0, "m"),
            ("position", 2.0, "m"),
        ]))
        .expect("at support B");
        assert!(value(&r, "reaction_a").abs() <= 1e-12);
        close(value(&r, "reaction_b"), 1000.0);
        close(value(&r, "maximum_shear"), 0.0);
        close(value(&r, "maximum_bending_moment"), 0.0);
    }

    #[test]
    fn point_load_needs_its_position() {
        let e = call(&beam(&[
            ("point_load", 1000.0, "N"),
            ("position", 2.0, "m"),
        ]))
        .expect_err("missing");
        assert_eq!(e.0[0].code, ErrorCode::MissingInput);
        assert_eq!(e.0[0].input.as_deref(), Some("point_load_position"));
        // Without a point load the position is not needed.
        assert!(call(&beam(&[("udl", 1.0, "N/m"), ("position", 2.0, "m")])).is_ok());
    }

    #[test]
    fn positions_beyond_the_span_are_out_of_domain() {
        let e = call(&beam(&[("udl", 1.0, "N/m"), ("position", 4.5, "m")])).expect_err("x > L");
        assert_eq!(e.0[0].code, ErrorCode::OutOfDomain);
        assert_eq!(e.0[0].input.as_deref(), Some("position"));
        let e = call(&beam(&[
            ("point_load", 1.0, "N"),
            ("point_load_position", 5.0, "m"),
            ("position", 2.0, "m"),
        ]))
        .expect_err("a > L");
        assert_eq!(e.0[0].input.as_deref(), Some("point_load_position"));
    }

    #[test]
    fn negative_loads_and_stiffness_are_out_of_domain() {
        let e = call(&beam(&[("udl", -1.0, "N/m"), ("position", 2.0, "m")])).expect_err("w < 0");
        assert_eq!(e.0[0].code, ErrorCode::OutOfDomain);
        let mut i = beam(&[("position", 2.0, "m")]);
        i[1].1 = 0.0; // E
        let e = call(&i).expect_err("E = 0");
        assert_eq!(e.0[0].input.as_deref(), Some("elastic_modulus"));
    }

    #[test]
    fn trace_is_in_internal_units() {
        let r = call(&beam(&[("udl", 1.0, "kN/m"), ("position", 2.0, "m")])).expect("ok");
        assert_eq!(r.trace.len(), 12);
        // R_A, R_B, EI, y_w, y_P, y, θ_A, two support-side shears, max |V|, max M and its station.
        let units: Vec<_> = r.trace.iter().map(|s| s.unit.as_deref()).collect();
        assert_eq!(
            units,
            [
                Some("N"),
                Some("N"),
                Some("N*m^2"),
                Some("m"),
                Some("m"),
                Some("m"),
                Some("rad"),
                Some("N"),
                Some("N"),
                Some("N"),
                Some("N*m"),
                Some("m")
            ]
        );
        // The steps that are outputs carry the same numbers (this call asks for SI output units).
        let step = |k: usize| r.trace[k].value.expect("numeric step");
        close(step(0), value(&r, "reaction_a"));
        close(step(1), value(&r, "reaction_b"));
        close(step(5), value(&r, "deflection"));
        close(step(6), value(&r, "end_slope_a"));
        close(step(9), value(&r, "maximum_shear"));
        close(step(10), value(&r, "maximum_bending_moment"));
        close(step(11), value(&r, "maximum_bending_moment_position"));
    }

    fn call_cantilever(
        inputs: &[(&str, f64, &str)],
    ) -> Result<crate::Response, crate::ErrorEnvelope> {
        let mut r = Registry::new();
        r.register(Box::new(CantileverBeam))
            .expect("valid cantilever descriptor");
        r.call(&Request {
            id: "structural.beam.cantilever".into(),
            version: Some(1),
            inputs: inputs
                .iter()
                .map(|(k, v, u)| {
                    let value = InputValue {
                        unit: Some((*u).to_owned()),
                        ..InputValue::number(*v)
                    };
                    ((*k).to_owned(), value)
                })
                .collect(),
            output_units: [
                ("reaction_a", "N"),
                ("reaction_moment_a", "N*m"),
                ("deflection", "m"),
                ("free_end_slope", "rad"),
                ("maximum_shear", "N"),
                ("maximum_shear_position", "m"),
                ("maximum_bending_moment", "N*m"),
                ("maximum_bending_moment_position", "m"),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        })
    }

    #[test]
    fn cantilever_udl_closed_forms() {
        // Tip deflection −wL⁴/(8EI), free-end slope −wL³/(6EI), holding moment wL²/2, hogging M_max = −wL²/2.
        let (w, l, ei): (f64, f64, f64) = (1000.0, 4.0, 1e6);
        let r = call_cantilever(&beam(&[("udl", w, "N/m"), ("position", l, "m")]))
            .expect("cantilever udl");
        close(value(&r, "reaction_a"), w * l);
        close(value(&r, "reaction_moment_a"), 0.5 * w * l * l);
        close(value(&r, "deflection"), -w * l.powi(4) / (8.0 * ei));
        close(value(&r, "free_end_slope"), -w * l.powi(3) / (6.0 * ei));
        close(value(&r, "maximum_shear"), w * l);
        close(value(&r, "maximum_shear_position"), 0.0);
        close(value(&r, "maximum_bending_moment"), -0.5 * w * l * l);
        close(value(&r, "maximum_bending_moment_position"), 0.0);
    }

    #[test]
    fn cantilever_tip_and_interior_point_load_closed_forms() {
        // Tip load P at a = L: y(L) = −PL³/(3EI), θ(L) = −PL²/(2EI).
        let (p, l, ei): (f64, f64, f64) = (1000.0, 4.0, 1e6);
        let tip = call_cantilever(&beam(&[
            ("point_load", p, "N"),
            ("point_load_position", l, "m"),
            ("position", l, "m"),
        ]))
        .expect("tip load");
        close(value(&tip, "reaction_a"), p);
        close(value(&tip, "reaction_moment_a"), p * l);
        close(value(&tip, "deflection"), -p * l.powi(3) / (3.0 * ei));
        close(value(&tip, "free_end_slope"), -p * l * l / (2.0 * ei));
        close(value(&tip, "maximum_bending_moment"), -p * l);

        // Interior load at a = 2 m: fixed end zero, continuous at x = a, straight tangent beyond x = a.
        let a = 2.0;
        let at_wall = call_cantilever(&beam(&[
            ("point_load", p, "N"),
            ("point_load_position", a, "m"),
            ("position", 0.0, "m"),
        ]))
        .expect("at wall");
        assert!(value(&at_wall, "deflection").abs() <= 1e-18);

        let just_left = call_cantilever(&beam(&[
            ("point_load", p, "N"),
            ("point_load_position", a, "m"),
            ("position", a, "m"),
        ]))
        .expect("at a");
        let just_right = call_cantilever(&beam(&[
            ("point_load", p, "N"),
            ("point_load_position", a, "m"),
            ("position", a + 1e-12, "m"),
        ]))
        .expect("past a");
        let expected_y_a = -p * a.powi(3) / (3.0 * ei);
        close(value(&just_left, "deflection"), expected_y_a);
        assert!(
            (value(&just_left, "deflection") - value(&just_right, "deflection")).abs() <= 1e-12
        );

        let at_free = call_cantilever(&beam(&[
            ("point_load", p, "N"),
            ("point_load_position", a, "m"),
            ("position", l, "m"),
        ]))
        .expect("beyond load");
        close(
            value(&at_free, "deflection"),
            -p * a * a * (3.0 * l - a) / (6.0 * ei),
        );
        close(value(&at_free, "free_end_slope"), -p * a * a / (2.0 * ei));
    }

    #[test]
    fn cantilever_combined_edge_cases_and_errors() {
        // Load at fixed wall a = 0 goes straight into support reaction without internal shear/moment/deflection.
        let wall = call_cantilever(&beam(&[
            ("point_load", 1000.0, "N"),
            ("point_load_position", 0.0, "m"),
            ("position", 3.0, "m"),
        ]))
        .expect("load at wall");
        close(value(&wall, "reaction_a"), 1000.0);
        close(value(&wall, "reaction_moment_a"), 0.0);
        close(value(&wall, "maximum_shear"), 0.0);
        close(value(&wall, "maximum_bending_moment"), 0.0);
        close(value(&wall, "deflection"), 0.0);
        close(value(&wall, "free_end_slope"), 0.0);

        // Zero loads skip unused span powers cleanly.
        let unloaded = call_cantilever(&[
            ("span", 1e105, "m"),
            ("elastic_modulus", 1.0, "Pa"),
            ("second_moment", 1.0, "m^4"),
            ("position", 1.0, "m"),
        ])
        .expect("zero load");
        close(value(&unloaded, "deflection"), 0.0);

        // Missing point_load_position and out-of-domain bounds report cleanly.
        let missing_a =
            call_cantilever(&beam(&[("point_load", 500.0, "N"), ("position", 1.0, "m")]))
                .expect_err("missing a");
        assert_eq!(missing_a.0[0].code, ErrorCode::MissingInput);
        assert_eq!(missing_a.0[0].input.as_deref(), Some("point_load_position"));

        let past_span = call_cantilever(&beam(&[("position", 4.5, "m")])).expect_err("x > L");
        assert_eq!(past_span.0[0].code, ErrorCode::OutOfDomain);
        assert_eq!(past_span.0[0].input.as_deref(), Some("position"));

        // Trace uses SI internal units and matches SI outputs step-for-step.
        let r = call_cantilever(&beam(&[
            ("udl", 2.0, "kN/m"),
            ("point_load", 5.0, "kN"),
            ("point_load_position", 3.0, "m"),
            ("position", 4.0, "m"),
        ]))
        .expect("trace check");
        assert_eq!(r.trace.len(), 11);
        let step = |k: usize| r.trace[k].value.expect("numeric step");
        close(step(0), value(&r, "reaction_a"));
        close(step(1), value(&r, "reaction_moment_a"));
        close(step(5), value(&r, "deflection"));
        close(step(6), value(&r, "free_end_slope"));
        close(step(8), value(&r, "maximum_shear"));
        close(step(9), value(&r, "maximum_bending_moment"));
        close(step(10), value(&r, "maximum_bending_moment_position"));
    }

    #[test]
    fn c10_combined_udl_and_offcenter_point_load_unit_invariance() {
        let ft = 0.3048_f64;
        let kip = 4_448.221_615_260_5_f64;
        let ksi = 6_894_757.293_168_361_f64;
        let inch4 = 0.0254_f64.powi(4);

        let imperial = call(&[
            ("span", 12.0, "ft"),
            ("udl", 0.010, "kip/ft"),
            ("point_load", 6.0, "kip"),
            ("point_load_position", 4.0, "ft"),
            ("elastic_modulus", 29_000.0, "ksi"),
            ("second_moment", 100.0, "in^4"),
            ("position", 4.0, "ft"),
        ])
        .expect("Dupen imperial");
        let si = call(&[
            ("span", 12.0 * ft, "m"),
            ("udl", 0.010 * kip / ft, "N/m"),
            ("point_load", 6.0 * kip, "N"),
            ("point_load_position", 4.0 * ft, "m"),
            ("elastic_modulus", 29_000.0 * ksi, "Pa"),
            ("second_moment", 100.0 * inch4, "m^4"),
            ("position", 4.0 * ft, "m"),
        ])
        .expect("Dupen SI");
        for name in [
            "reaction_a",
            "reaction_b",
            "deflection",
            "end_slope_a",
            "maximum_shear",
            "maximum_bending_moment",
            "maximum_bending_moment_position",
        ] {
            close(value(&imperial, name), value(&si, name));
        }
        close(value(&imperial, "reaction_a"), 4.06 * kip);
        close(value(&imperial, "reaction_b"), 2.06 * kip);
        close(value(&imperial, "maximum_bending_moment"), 16.16 * kip * ft);
    }

    #[test]
    fn cantilever_end_point_load_has_no_shear_cancellation() {
        let r = call_cantilever(&beam(&[
            ("udl", 1.0, "N/m"),
            ("point_load", 1e18, "N"),
            ("point_load_position", 0.0, "m"),
            ("position", 2.0, "m"),
        ]))
        .expect("extreme point load at wall");
        close(value(&r, "reaction_a"), 1e18 + 4.0);
        close(value(&r, "maximum_shear"), 4.0);
        close(value(&r, "maximum_bending_moment"), -8.0);
    }

    #[test]
    fn simply_supported_end_point_load_has_no_shear_or_moment_cancellation() {
        for (a, exp_ra, exp_rb, exp_vmax_x) in [
            (0.0, 1e18 + 50.0, 50.0, 0.0),
            (10.0, 50.0, 1e18 + 50.0, 0.0),
        ] {
            let r = call(&[
                ("span", 10.0, "m"),
                ("elastic_modulus", 200.0, "GPa"),
                ("second_moment", 1e8, "mm^4"),
                ("udl", 10.0, "N/m"),
                ("point_load", 1e18, "N"),
                ("point_load_position", a, "m"),
                ("position", 5.0, "m"),
            ])
            .expect("extreme support load");
            close(value(&r, "reaction_a"), exp_ra);
            close(value(&r, "reaction_b"), exp_rb);
            close(value(&r, "maximum_shear"), 50.0);
            close(value(&r, "maximum_shear_position"), exp_vmax_x);
            close(value(&r, "maximum_bending_moment"), 125.0);
            close(value(&r, "maximum_bending_moment_position"), 5.0);
        }
    }
}
