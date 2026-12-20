// Provenance: Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 17:50 IST · last edited 2026-12-10 18:55 IST by Google Gemini (runtime model ID unavailable)

//! Stage 2 beam: prismatic overhanging single-span beam (`structural.beam.overhanging` v1, ADR 0018).

use super::{
    FORCE, FORCE_PER_LENGTH, In, LENGTH, MOMENT, PRESSURE, SECOND_MOMENT, check_all_finite,
    clean_zero, divide_by_rigidity, input, output, signed_extreme_moment,
    validate_point_load_position, validate_rigidity,
};
use crate::{CalcError, Calculation, Context, Descriptor, ErrorCode, Inputs, Outputs, Range};
use std::sync::LazyLock;

/// Overhanging single-span beam: pin at A, roller at B, optional left and/or right overhangs.
#[derive(Debug, Default)]
pub struct OverhangingBeam;

static OVERHANGING_BEAM: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "structural.beam.overhanging".into(),
    version: 1,
    title: "Overhanging beam: reactions, shear, hogging and sagging moments, deflection".into(),
    summary: "A prismatic single-span beam on pin support A and roller support B with optional unrestrained \
              left and/or right overhangs (overhang_left + overhang_right > 0). Coordinates are measured from \
              the left free end (x = 0) across total length L_total = overhang_left + main_span + overhang_right, \
              with support A at x_A = overhang_left and support B at x_B = overhang_left + main_span. Carries a \
              full-beam downward UDL w, an optional point load P at position a, and optional tip loads at the \
              free overhang ends. Reports vertical reactions (negative on uplift), upward-positive deflection via \
              singularity integration, maximum shear, and sagging/hogging bending moment extrema."
        .into(),
    inputs: vec![
        input(In {
            name: "main_span",
            description: "Distance L between support A and support B",
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        input(In {
            name: "overhang_left",
            description: "Length L_l of the free cantilever overhang to the left of support A (0 for none)",
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "overhang_right",
            description: "Length L_r of the free cantilever overhang to the right of support B (0 for none; at least one overhang must exceed 0)",
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "udl",
            description: "Uniformly distributed load w over the entire beam length L_total, acting downward",
            dimension: FORCE_PER_LENGTH,
            si: "N/m",
            display: "kN/m",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "point_load",
            description: "Concentrated point load P acting downward at `point_load_position`",
            dimension: FORCE,
            si: "N",
            display: "kN",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "point_load_position",
            description: "Distance a of `point_load` from the left free end (0 ≤ a ≤ L_total); required when point_load > 0",
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: false,
            default: None,
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "overhang_left_point_load",
            description: "Concentrated tip load P_l acting downward at the left overhang tip (x = 0); requires overhang_left > 0",
            dimension: FORCE,
            si: "N",
            display: "kN",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "overhang_right_point_load",
            description: "Concentrated tip load P_r acting downward at the right overhang tip (x = L_total); requires overhang_right > 0",
            dimension: FORCE,
            si: "N",
            display: "kN",
            required: false,
            default: Some(0.0),
            domain: Range::at_least(0.0),
        }),
        input(In {
            name: "elastic_modulus",
            description: "Young's modulus E of the beam material",
            dimension: PRESSURE,
            si: "Pa",
            display: "GPa",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        input(In {
            name: "second_moment",
            description: "Second moment of area I of the beam cross-section about the bending axis",
            dimension: SECOND_MOMENT,
            si: "m^4",
            display: "mm^4",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        input(In {
            name: "position",
            description: "Distance x from the left free end (0 ≤ x ≤ L_total) where deflection is evaluated",
            dimension: LENGTH,
            si: "m",
            display: "m",
            required: true,
            default: None,
            domain: Range::at_least(0.0),
        }),
    ],
    groups: Vec::new(),
    outputs: vec![
        output(
            "reaction_a",
            "Vertical reaction at support A (x_A = overhang_left), upward positive (negative indicates uplift)",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "reaction_b",
            "Vertical reaction at support B (x_B = overhang_left + main_span), upward positive (negative indicates uplift)",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "deflection",
            "Vertical deflection at `position`, upward positive (downward deflection is negative)",
            LENGTH,
            "m",
            "mm",
        ),
        output(
            "maximum_shear",
            "Maximum absolute internal shear force |V| along the beam",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "maximum_shear_position",
            "Distance from the left free end where maximum absolute shear occurs",
            LENGTH,
            "m",
            "m",
        ),
        output(
            "maximum_positive_bending_moment",
            "Peak sagging (positive) bending moment across the beam (0 when hogging throughout)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_negative_bending_moment",
            "Peak hogging (negative) bending moment across the beam, negative signed (0 when sagging throughout)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_bending_moment",
            "Signed internal bending moment at the station of greatest absolute magnitude |M| (hogging is negative)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_bending_moment_position",
            "Distance from the left free end where maximum |M| occurs",
            LENGTH,
            "m",
            "m",
        ),
    ],
    references: vec![
        "F. Udoeyo, Structural Analysis (Temple University, 2020), §1.4 Example 4.4: overhanging beam support \
         reactions, shear diagram jumps, and sagging/hogging bending moment peaks. CC BY-NC-ND 4.0."
            .into(),
        "J. Lord et al., Strength of Materials (Virginia Tech), Appendix B and Ch. 11: Euler–Bernoulli \
         superposition and singularity elastic curves. CC BY-NC-SA 4.0."
            .into(),
    ],
    assumptions: vec![
        "Euler–Bernoulli beam theory: small deflections, plane sections remain plane, shear deformation ignored."
            .into(),
        "Linear elastic, prismatic beam: E and I are constant along the entire length L_total.".into(),
        "Supports at A and B provide vertical restraint without moment restraint and do not settle.".into(),
        "Applied loads act vertically downward; deflection is positive upward and internal bending moment is \
         sagging positive."
            .into(),
        super::super::NO_VALIDITY_RANGE.into(),
    ],
    validity: Vec::new(),
    examples: vec![
        "tests/reference/structural.beam.overhanging/udoeyo-ex4-4.json".into(),
        "tests/reference/structural.beam.overhanging/overhang-tip-deflection.json".into(),
    ],
}
});

struct OverhangParams {
    l_l: f64,
    l: f64,
    l_total: f64,
    w: f64,
    p_l: f64,
    p: f64,
    a: f64,
    p_r: f64,
    ei: f64,
    x: f64,
}

fn parse_overhang_params(inputs: &Inputs) -> Result<OverhangParams, CalcError> {
    let l = inputs.require("main_span")?;
    let l_l = inputs.require("overhang_left")?;
    let l_r = inputs.require("overhang_right")?;
    let w = inputs.require("udl")?;
    let p = inputs.require("point_load")?;
    let p_l = inputs.require("overhang_left_point_load")?;
    let p_r = inputs.require("overhang_right_point_load")?;
    let e = inputs.require("elastic_modulus")?;
    let i = inputs.require("second_moment")?;
    let x = inputs.require("position")?;

    let l_total = l_l + l + l_r;
    if !l_total.is_finite() {
        return Err(CalcError::new(
            ErrorCode::OutOfDomain,
            "the total overhanging beam length is outside the numeric range of the calculation",
        ));
    }

    let mut errors = Vec::new();
    if l_l <= 0.0 && l_r <= 0.0 {
        errors.push(CalcError::for_input(
            ErrorCode::OutOfDomain,
            "overhang_right",
            "both overhang_left and overhang_right are 0; at least one overhang must be greater than 0 (use structural.beam.simply_supported when both are 0)",
        ));
    }
    if p_l > 0.0 && l_l <= 0.0 {
        errors.push(CalcError::for_input(
            ErrorCode::OutOfDomain,
            "overhang_left_point_load",
            "overhang_left_point_load requires overhang_left > 0",
        ));
    }
    if p_r > 0.0 && l_r <= 0.0 {
        errors.push(CalcError::for_input(
            ErrorCode::OutOfDomain,
            "overhang_right_point_load",
            "overhang_right_point_load requires overhang_right > 0",
        ));
    }
    if x > l_total {
        errors.push(CalcError::for_input(
            ErrorCode::OutOfDomain,
            "position",
            format!("position {x} m is beyond total beam length ({l_total} m)"),
        ));
    }
    let a = validate_point_load_position(inputs, p, l_total, "total beam length", &mut errors);
    if let Some(first) = errors.into_iter().next() {
        // compute() returns one error; the registry has already reported every per-input domain problem.
        return Err(first);
    }
    let ei = validate_rigidity(e, i, None)?;
    Ok(OverhangParams {
        l_l,
        l,
        l_total,
        w,
        p_l,
        p,
        a,
        p_r,
        ei,
        x,
    })
}

/// Particular singularity integral of `EI·y(x)` omitting homogeneous `C1·x + C2`, skipping zero forces.
fn particular_deflection_numerator(x: f64, w: f64, forces: &[(f64, f64)]) -> f64 {
    let udl_term = if w == 0.0 || x == 0.0 {
        0.0
    } else {
        -(w / 24.0) * x.powi(4)
    };
    let mut load_term = 0.0;
    for &(xf, fk) in forces {
        if fk != 0.0 && x > xf {
            load_term -= (fk / 6.0) * (x - xf).powi(3);
        }
    }
    udl_term + load_term
}

/// Internal shear just to the right of `s` (for `s < l_total`).
fn shear_right_of(s: f64, w: f64, forces: &[(f64, f64)]) -> f64 {
    let mut v = if w == 0.0 { 0.0 } else { -w * s };
    for &(xf, fk) in forces {
        if fk != 0.0 && xf <= s {
            v -= fk;
        }
    }
    v
}

/// Internal bending moment `M(x)` (sagging positive) via exact singularity brackets.
fn moment_at_station(x: f64, w: f64, forces: &[(f64, f64)]) -> f64 {
    let mut m = if w == 0.0 || x == 0.0 {
        0.0
    } else {
        -0.5 * w * x * x
    };
    for &(xf, fk) in forces {
        if fk != 0.0 && x > xf {
            m -= fk * (x - xf);
        }
    }
    clean_zero(m)
}

/// Internal bending moment `M(x)` (sagging positive) from the right free end (`x >= x_b`),
/// avoiding reaction cancellation on the right overhang and at support B.
fn moment_from_right(x: f64, w: f64, l_total: f64, p_beam: f64, a: f64, p_r: f64) -> f64 {
    let d_end = l_total - x;
    let mut m = if w == 0.0 || d_end == 0.0 {
        0.0
    } else {
        -0.5 * w * d_end * d_end
    };
    if p_r != 0.0 && d_end > 0.0 {
        m -= p_r * d_end;
    }
    if p_beam != 0.0 && a > x {
        m -= p_beam * (a - x);
    }
    clean_zero(m)
}

impl Calculation for OverhangingBeam {
    fn descriptor(&self) -> &Descriptor {
        &OVERHANGING_BEAM
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let OverhangParams {
            l_l,
            l,
            l_total,
            w,
            p_l,
            p,
            a,
            p_r,
            ei,
            x,
        } = parse_overhang_params(inputs)?;

        let x_a = l_l;
        let x_b = l_l + l;
        ctx.step(
            "L_total = overhang_left + main_span + overhang_right",
            l_total,
            Some("m"),
        );

        // A point load directly on a support transfers into that support and does not load the beam.
        // Use exact total_cmp (after normalizing -0.0) so clippy::float_cmp stays clean without
        // snapping an off-support load into a support under extreme magnitudes.
        let (p_at_a, p_at_b) = if p == 0.0 {
            (0.0, 0.0)
        } else if clean_zero(a).total_cmp(&clean_zero(x_a)).is_eq() {
            (p, 0.0)
        } else if clean_zero(a).total_cmp(&clean_zero(x_b)).is_eq() {
            (0.0, p)
        } else {
            (0.0, 0.0)
        };
        let p_beam = if p_at_a == 0.0 && p_at_b == 0.0 {
            p
        } else {
            0.0
        };

        // Equilibrium about A and B for beam loads only. Computing both reactions
        // directly avoids catastrophic subtraction when a point load is very large.
        let total_udl = if w == 0.0 { 0.0 } else { w * l_total };
        let udl_moment_a = if w == 0.0 {
            0.0
        } else {
            total_udl * (0.5 * l_total - x_a)
        };
        let udl_moment_b = if w == 0.0 {
            0.0
        } else {
            total_udl * (x_b - 0.5 * l_total)
        };
        let p_l_moment_a = if p_l == 0.0 { 0.0 } else { p_l * (-x_a) };
        let p_beam_moment_a = if p_beam == 0.0 {
            0.0
        } else {
            p_beam * (a - x_a)
        };
        let p_r_moment_a = if p_r == 0.0 {
            0.0
        } else {
            p_r * (l_total - x_a)
        };
        let p_l_moment_b = if p_l == 0.0 { 0.0 } else { p_l * x_b };
        let p_beam_moment_b = if p_beam == 0.0 {
            0.0
        } else {
            p_beam * (x_b - a)
        };
        let p_r_moment_b = if p_r == 0.0 {
            0.0
        } else {
            p_r * (x_b - l_total)
        };
        let reaction_b_beam =
            clean_zero((udl_moment_a + p_l_moment_a + p_beam_moment_a + p_r_moment_a) / l);
        let reaction_a_beam =
            clean_zero((udl_moment_b + p_l_moment_b + p_beam_moment_b + p_r_moment_b) / l);
        let reaction_b = clean_zero(reaction_b_beam + p_at_b);
        let reaction_a = clean_zero(reaction_a_beam + p_at_a);

        ctx.step("R_B = ΣM_A(loads) / L", reaction_b, Some("N"));
        ctx.step("R_A = ΣF_down − R_B", reaction_a, Some("N"));
        ctx.step("EI = E·I", ei, Some("N*m^2"));

        // Singularity vertical force list (downward positive; upward reactions negative).
        // Support point loads are excluded so the small beam response cannot cancel against them.
        let mut forces = Vec::with_capacity(5);
        if p_l != 0.0 {
            forces.push((0.0, p_l));
        }
        if reaction_a_beam != 0.0 {
            forces.push((x_a, -reaction_a_beam));
        }
        if p_beam != 0.0 {
            forces.push((a, p_beam));
        }
        if reaction_b_beam != 0.0 {
            forces.push((x_b, -reaction_b_beam));
        }
        if p_r != 0.0 {
            forces.push((l_total, p_r));
        }

        let fa = particular_deflection_numerator(x_a, w, &forces);
        let fb = particular_deflection_numerator(x_b, w, &forces);
        let c1 = (fa - fb) / l;
        let c2 = -fa - c1 * x_a;
        let fx = particular_deflection_numerator(x, w, &forces);
        let deflection = clean_zero(divide_by_rigidity(c1 * x + c2 + fx, 1.0, ei));
        ctx.step("y = (C₁·x + C₂ + EI·y_part(x)) / EI", deflection, Some("m"));

        // Smooth breakpoint scan for global V_max and M extrema.
        let mut bps = vec![0.0, l_total];
        if x_a > 0.0 && x_a < l_total {
            bps.push(x_a);
        }
        if x_b > 0.0 && x_b < l_total {
            bps.push(x_b);
        }
        if p_beam != 0.0 && a > 0.0 && a < l_total {
            bps.push(a);
        }
        bps.sort_by(f64::total_cmp);
        bps.dedup_by(|left, right| left.total_cmp(right).is_eq());

        let mut max_shear = 0.0_f64;
        let mut max_shear_pos = 0.0_f64;
        let moment_at = |s: f64| {
            // Pin/free outer ends with no applied end couples have zero bending moment identically.
            if s == 0.0 || s.total_cmp(&l_total).is_eq() {
                0.0
            } else if s >= x_b {
                moment_from_right(s, w, l_total, p_beam, a, p_r)
            } else {
                moment_at_station(s, w, &forces)
            }
        };
        let mut m_samples: Vec<(f64, f64)> = bps.iter().map(|&s| (s, moment_at(s))).collect();

        for win in bps.windows(2) {
            let (s0, s1) = (win[0], win[1]);
            let v0 = shear_right_of(s0, w, &forces);
            let v1 = v0 - if w == 0.0 { 0.0 } else { w * (s1 - s0) };
            for &(pos, v) in &[(s0, v0), (s1, v1)] {
                let mag = v.abs();
                if mag > max_shear {
                    max_shear = mag;
                    max_shear_pos = pos;
                }
            }
            if w > 0.0 {
                let x_zero = s0 + v0 / w;
                if x_zero.is_finite() && x_zero > s0 && x_zero < s1 {
                    m_samples.push((x_zero, moment_at(x_zero)));
                }
            }
        }
        m_samples.sort_by(|left, right| left.0.total_cmp(&right.0));
        let max_pos_m = clean_zero(m_samples.iter().map(|&(_, m)| m).fold(0.0_f64, f64::max));
        let max_neg_m = clean_zero(m_samples.iter().map(|&(_, m)| m).fold(0.0_f64, f64::min));
        let (max_m, max_m_pos) = signed_extreme_moment(&m_samples);

        check_all_finite(&[
            reaction_a, reaction_b, deflection, max_shear, max_pos_m, max_neg_m, max_m,
        ])?;

        ctx.step("|V|_max = max(|V(x)|)", max_shear, Some("N"));
        ctx.step("x_V", max_shear_pos, Some("m"));
        ctx.step("M_pos,max = max(0, M(x))", max_pos_m, Some("N*m"));
        ctx.step("M_neg,max = min(0, M(x))", max_neg_m, Some("N*m"));
        ctx.step("M_max = M(x_M) at greatest |M|", max_m, Some("N*m"));
        ctx.step("x_M", max_m_pos, Some("m"));

        Ok(Outputs::new()
            .with("reaction_a", reaction_a)
            .with("reaction_b", reaction_b)
            .with("deflection", deflection)
            .with("maximum_shear", max_shear)
            .with("maximum_shear_position", max_shear_pos)
            .with("maximum_positive_bending_moment", max_pos_m)
            .with("maximum_negative_bending_moment", max_neg_m)
            .with("maximum_bending_moment", max_m)
            .with("maximum_bending_moment_position", max_m_pos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InputValue, Registry, Request};

    fn call_overhang(
        inputs: &[(&str, f64, &str)],
    ) -> Result<crate::Response, crate::ErrorEnvelope> {
        let mut r = Registry::new();
        r.register(Box::new(OverhangingBeam))
            .expect("valid overhanging beam descriptor");
        r.call(&Request {
            id: "structural.beam.overhanging".into(),
            version: Some(1),
            inputs: inputs
                .iter()
                .map(|(k, v, u)| {
                    (
                        (*k).to_owned(),
                        InputValue {
                            unit: Some((*u).to_owned()),
                            ..InputValue::number(*v)
                        },
                    )
                })
                .collect(),
            output_units: [
                ("reaction_a", "N"),
                ("reaction_b", "N"),
                ("deflection", "m"),
                ("maximum_shear", "N"),
                ("maximum_shear_position", "m"),
                ("maximum_positive_bending_moment", "N*m"),
                ("maximum_negative_bending_moment", "N*m"),
                ("maximum_bending_moment", "N*m"),
                ("maximum_bending_moment_position", "m"),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        })
    }

    fn val(r: &crate::Response, k: &str) -> f64 {
        r.outputs[k].value.as_scalar().expect("scalar")
    }

    fn close(got: f64, expected: f64) {
        let scale = expected.abs().max(1.0);
        assert!(
            (got - expected).abs() <= 1e-11 * scale,
            "got {got}, expected {expected}"
        );
    }

    #[test]
    fn udoeyo_ex4_4_reactions_shear_and_moments() {
        let r = call_overhang(&[
            ("main_span", 6.0, "ft"),
            ("overhang_right", 2.0, "ft"),
            ("udl", 8.0, "kip/ft"),
            ("point_load", 14.0, "kip"),
            ("point_load_position", 3.0, "ft"),
            ("overhang_right_point_load", 10.0, "kip"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1e-4, "m^4"),
            ("position", 6.0, "ft"),
        ])
        .expect("ok");
        // Verify exact SI conversion ratios against kip and ft values (25 kip, 63 kip, 37 kip, +39, -36 kip*ft).
        let kip = 4_448.221_615_260_5;
        let ft = 0.3048;
        close(val(&r, "reaction_a"), 25.0 * kip);
        close(val(&r, "reaction_b"), 63.0 * kip);
        close(val(&r, "maximum_shear"), 37.0 * kip);
        close(val(&r, "maximum_shear_position"), 6.0 * ft);
        close(val(&r, "maximum_positive_bending_moment"), 39.0 * kip * ft);
        close(val(&r, "maximum_negative_bending_moment"), -36.0 * kip * ft);
        close(val(&r, "maximum_bending_moment"), 39.0 * kip * ft);
        close(val(&r, "maximum_bending_moment_position"), 3.0 * ft);
        assert!(val(&r, "deflection").abs() <= 1e-16);
    }

    #[test]
    fn tip_deflection_uplift_and_symmetry() {
        let (l, l_r, p, ei) = (6.0, 2.0, 30_000.0, 200e9 * 1.5e-4);
        let tip = call_overhang(&[
            ("main_span", l, "m"),
            ("overhang_right", l_r, "m"),
            ("overhang_right_point_load", p, "N"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1.5e8, "mm^4"),
            ("position", l + l_r, "m"),
        ])
        .expect("tip");
        close(val(&tip, "reaction_a"), -10_000.0);
        close(val(&tip, "reaction_b"), 40_000.0);
        close(
            val(&tip, "deflection"),
            -p * l_r * l_r * (l + l_r) / (3.0 * ei),
        );
        close(val(&tip, "maximum_negative_bending_moment"), -60_000.0);
        close(val(&tip, "maximum_positive_bending_moment"), 0.0);
        close(val(&tip, "maximum_bending_moment"), -60_000.0);
        close(val(&tip, "maximum_bending_moment_position"), 6.0);

        // Mirror image to left overhang flips reactions symmetrically and gives identical tip deflection.
        let left_tip = call_overhang(&[
            ("main_span", l, "m"),
            ("overhang_left", l_r, "m"),
            ("overhang_left_point_load", p, "N"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1.5e8, "mm^4"),
            ("position", 0.0, "m"),
        ])
        .expect("left tip");
        close(val(&left_tip, "reaction_b"), -10_000.0);
        close(val(&left_tip, "reaction_a"), 40_000.0);
        close(val(&left_tip, "deflection"), val(&tip, "deflection"));
        close(val(&left_tip, "maximum_bending_moment"), -60_000.0);
        close(val(&left_tip, "maximum_bending_moment_position"), l_r);
    }

    #[test]
    fn guards_zero_overhang_missing_overhang_tip_and_large_unloaded() {
        let zero_oh = call_overhang(&[
            ("main_span", 6.0, "m"),
            ("udl", 5.0, "kN/m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1e8, "mm^4"),
            ("position", 3.0, "m"),
        ])
        .expect_err("zero overhang");
        assert_eq!(zero_oh.0[0].code, ErrorCode::OutOfDomain);
        assert_eq!(zero_oh.0[0].input.as_deref(), Some("overhang_right"));

        let missing_left = call_overhang(&[
            ("main_span", 6.0, "m"),
            ("overhang_right", 2.0, "m"),
            ("overhang_left_point_load", 10.0, "kN"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1e8, "mm^4"),
            ("position", 3.0, "m"),
        ])
        .expect_err("left load without left overhang");
        assert_eq!(
            missing_left.0[0].input.as_deref(),
            Some("overhang_left_point_load")
        );

        let huge_unloaded = call_overhang(&[
            ("main_span", 1e105, "m"),
            ("overhang_right", 1e104, "m"),
            ("elastic_modulus", 1.0, "Pa"),
            ("second_moment", 1.0, "m^4"),
            ("position", 1.0, "m"),
        ])
        .expect("unloaded survives");
        close(val(&huge_unloaded, "deflection"), 0.0);

        // Verify zero deflections at both supports even under full double-overhang combined loads.
        for x_s in [2.0, 8.0] {
            let sup = call_overhang(&[
                ("overhang_left", 2.0, "m"),
                ("main_span", 6.0, "m"),
                ("overhang_right", 2.5, "m"),
                ("udl", 5.0, "kN/m"),
                ("overhang_left_point_load", 7.0, "kN"),
                ("point_load", 14.0, "kN"),
                ("point_load_position", 5.3, "m"),
                ("overhang_right_point_load", 9.0, "kN"),
                ("elastic_modulus", 200.0, "GPa"),
                ("second_moment", 1.5e8, "mm^4"),
                ("position", x_s, "m"),
            ])
            .expect("support station");
            assert!(val(&sup, "deflection").abs() <= 1e-16);
        }
    }

    #[test]
    fn pure_tip_load_reports_exact_zero_maximum_positive_bending_moment() {
        for load_pos in [0.0, 11.3] {
            let r = call_overhang(&[
                ("overhang_left", 2.7, "m"),
                ("main_span", 5.9, "m"),
                ("overhang_right", 2.7, "m"),
                ("udl", 0.0, "N/m"),
                ("point_load", 123_456.789, "N"),
                ("point_load_position", load_pos, "m"),
                ("elastic_modulus", 200.0, "GPa"),
                ("second_moment", 1.5e8, "mm^4"),
                ("position", 5.65, "m"),
            ])
            .expect("tip load on overhang");
            assert_eq!(val(&r, "maximum_positive_bending_moment"), 0.0);
            close(
                val(&r, "maximum_negative_bending_moment"),
                -123_456.789 * 2.7,
            );
        }

        let tip_only = call_overhang(&[
            ("overhang_left", 2.7, "m"),
            ("main_span", 5.9, "m"),
            ("overhang_right", 2.7, "m"),
            ("overhang_right_point_load", 123_456.789, "N"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1.5e8, "mm^4"),
            ("position", 5.65, "m"),
        ])
        .expect("right tip load on overhang");
        assert_eq!(val(&tip_only, "maximum_positive_bending_moment"), 0.0);
    }

    #[test]
    fn extreme_point_load_at_support_preserves_udl_reactions_shear_moment_and_deflection() {
        let ei = 200e9 * 1.5e-4;
        let expected_deflection = -148.5 / ei;
        for (a, huge_reaction_a) in [(0.0, true), (6.0, false)] {
            // a = 0 m is support A (no left overhang); a = 6 m is support B.
            let r = call_overhang(&[
                ("main_span", 6.0, "m"),
                ("overhang_right", 2.0, "m"),
                ("udl", 12.0, "N/m"),
                ("point_load", 1e18, "N"),
                ("point_load_position", a, "m"),
                ("elastic_modulus", 200.0, "GPa"),
                ("second_moment", 1.5e8, "mm^4"),
                ("position", 3.0, "m"),
            ])
            .expect("extreme support load");
            // The support load transfers directly into its support. The UDL response on
            // the 6 m main span and 2 m overhang must stay exact and must not cancel away.
            if huge_reaction_a {
                close(val(&r, "reaction_b"), 64.0);
                assert!((val(&r, "reaction_a") - 1e18).abs() <= 128.0);
            } else {
                close(val(&r, "reaction_a"), 32.0);
                assert!((val(&r, "reaction_b") - 1e18).abs() <= 128.0);
            }
            close(val(&r, "maximum_shear"), 40.0);
            close(val(&r, "maximum_shear_position"), 6.0);
            close(val(&r, "maximum_positive_bending_moment"), 128.0 / 3.0);
            close(val(&r, "maximum_negative_bending_moment"), -24.0);
            close(val(&r, "maximum_bending_moment"), 128.0 / 3.0);
            close(val(&r, "maximum_bending_moment_position"), 8.0 / 3.0);
            close(val(&r, "deflection"), expected_deflection);
        }
    }

    #[test]
    fn extreme_point_load_at_either_support_with_left_overhang_preserves_udl_response() {
        for (a, huge_reaction_a) in [(2.0, true), (8.0, false)] {
            // Supports are at x_A = 2 m and x_B = 8 m on a 10 m double-overhang beam.
            let r = call_overhang(&[
                ("overhang_left", 2.0, "m"),
                ("main_span", 6.0, "m"),
                ("overhang_right", 2.0, "m"),
                ("udl", 12.0, "N/m"),
                ("point_load", 1e18, "N"),
                ("point_load_position", a, "m"),
                ("elastic_modulus", 200.0, "GPa"),
                ("second_moment", 1.5e8, "mm^4"),
                ("position", 5.0, "m"),
            ])
            .expect("extreme support load with left overhang");
            if huge_reaction_a {
                close(val(&r, "reaction_b"), 60.0);
                assert!((val(&r, "reaction_a") - 1e18).abs() <= 128.0);
            } else {
                close(val(&r, "reaction_a"), 60.0);
                assert!((val(&r, "reaction_b") - 1e18).abs() <= 128.0);
            }
            close(val(&r, "maximum_shear"), 36.0);
            close(val(&r, "maximum_shear_position"), 2.0);
            close(val(&r, "maximum_positive_bending_moment"), 30.0);
            close(val(&r, "maximum_negative_bending_moment"), -24.0);
            close(val(&r, "maximum_bending_moment"), 30.0);
            close(val(&r, "maximum_bending_moment_position"), 5.0);
        }
    }
}
