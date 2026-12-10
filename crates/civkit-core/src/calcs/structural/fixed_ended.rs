// Provenance: Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 17:50 IST · last edited 2026-12-10 18:55 IST by Google Gemini (runtime model ID unavailable)

//! Stage 3 beam: prismatic fixed-ended single-span beam (`structural.beam.fixed_ended` v1, ADR 0019).

use super::{
    BeamParams, FORCE, LENGTH, MOMENT, beam_inputs, check_all_finite, clean_zero,
    divide_by_rigidity, output, parse_beam_params, signed_extreme_moment, smooth_span_extrema,
};
use crate::{CalcError, Calculation, Context, Descriptor, Inputs, Outputs};
use std::sync::LazyLock;

/// Single-span prismatic beam fixed (built in) at both ends A (`x = 0`) and B (`x = L`).
#[derive(Debug, Default)]
pub struct FixedEndedBeam;

static FIXED_ENDED_BEAM: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "structural.beam.fixed_ended".into(),
    version: 1,
    title: "Fixed-ended beam: reactions, fixed-end moments, shear, moment and deflection".into(),
    summary: "A prismatic single-span beam rigidly fixed against rotation and displacement at both supports \
              A (x = 0) and B (x = L), carrying a full-span downward UDL w and an optional point load P at \
              distance a from A. Returns upward vertical reactions, resisting fixed-end wall moments M_FA and M_FB, \
              upward-positive Euler–Bernoulli deflection at x, maximum absolute shear, maximum positive sagging \
              moment, and the signed internal bending moment at the station of greatest absolute magnitude."
        .into(),
    inputs: beam_inputs(
        "Length L between fixed support A (x = 0) and fixed support B (x = L)",
        "fixed left support A",
    ),
    groups: Vec::new(),
    outputs: vec![
        output(
            "reaction_a",
            "Vertical reaction at fixed support A (x = 0), upward positive",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "reaction_b",
            "Vertical reaction at fixed support B (x = L), upward positive",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "reaction_moment_a",
            "Counter-clockwise fixed-end resisting moment at A (internal moment M(0) = −reaction_moment_a)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "reaction_moment_b",
            "Clockwise fixed-end resisting moment at B (internal moment M(L) = −reaction_moment_b)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "deflection",
            "Vertical deflection at x, upward positive (downward deflection is negative)",
            LENGTH,
            "m",
            "mm",
        ),
        output(
            "maximum_shear",
            "Maximum absolute internal shear force |V| over the open interior (0, L)",
            FORCE,
            "N",
            "kN",
        ),
        output(
            "maximum_shear_position",
            "Distance from left fixed support A where maximum absolute shear occurs",
            LENGTH,
            "m",
            "m",
        ),
        output(
            "maximum_positive_bending_moment",
            "Peak positive (sagging) bending moment inside the span (0 when non-positive throughout)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_bending_moment",
            "Signed internal bending moment at the station of greatest |M| over 0 ≤ x ≤ L (hogging is negative)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        output(
            "maximum_bending_moment_position",
            "Distance from left fixed support A where maximum |M| occurs (smallest x on ties)",
            LENGTH,
            "m",
            "m",
        ),
    ],
    references: vec![
        "F. Udoeyo, Structural Analysis (Temple University, 2020), Ch. 11 Table 11.1, Example 11.1 and Example \
         11.3: fixed-end moments for full-span UDLs, symmetric point loads, and eccentric point loads. \
         CC BY-NC-ND 4.0."
            .into(),
        "MIT OpenCourseWare 2.080J / 1.573J Structural Mechanics (T. Wierzbicki, Fall 2013), Lecture 5 eqs. \
         (5.46a–b)–(5.47) and Problem Set 7 Problem 8-2: clamped-clamped beam elastic curves and superposition. \
         CC BY-NC-SA 4.0."
            .into(),
    ],
    assumptions: vec![
        "Euler–Bernoulli beam theory: small deflections, plane sections remain plane, shear deformation ignored."
            .into(),
        "Linear elastic, prismatic beam: E and I are constant along the span.".into(),
        "Both ends A (x = 0) and B (x = L) are rigidly built-in with zero deflection and zero slope without support \
         settlement."
            .into(),
        "Loads act vertically downward and are combined by linear superposition.".into(),
        super::super::NO_VALIDITY_RANGE.into(),
    ],
    validity: Vec::new(),
    examples: vec![
        "tests/reference/structural.beam.fixed_ended/udoeyo-ex11-1-udl.json".into(),
        "tests/reference/structural.beam.fixed_ended/udoeyo-ex11-3-offcenter.json".into(),
        "tests/reference/structural.beam.fixed_ended/mit-ocw-combined.json".into(),
    ],
}
});

impl Calculation for FixedEndedBeam {
    fn descriptor(&self) -> &Descriptor {
        &FIXED_ENDED_BEAM
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let BeamParams { l, w, p, a, ei, x } = parse_beam_params(inputs)?;
        let b = l - a;
        let alpha = a / l;
        let beta = b / l;

        let fem_w = if w == 0.0 { 0.0 } else { w * l * l / 12.0 };
        let reaction_moment_a =
            clean_zero(fem_w + if p == 0.0 { 0.0 } else { p * a * beta * beta });
        let reaction_moment_b =
            clean_zero(fem_w + if p == 0.0 { 0.0 } else { p * alpha * alpha * b });

        let r_w = if w == 0.0 { 0.0 } else { 0.5 * w * l };
        let reaction_a = clean_zero(
            r_w + if p == 0.0 {
                0.0
            } else {
                p * beta * beta * (3.0 * alpha + beta)
            },
        );
        let reaction_b = clean_zero(
            r_w + if p == 0.0 {
                0.0
            } else {
                p * alpha * alpha * (alpha + 3.0 * beta)
            },
        );

        ctx.step(
            "M_FA = w·L²/12 + P·a·b²/L², b = L − a",
            reaction_moment_a,
            Some("N*m"),
        );
        ctx.step("M_FB = w·L²/12 + P·a²·b/L²", reaction_moment_b, Some("N*m"));
        ctx.step("R_A = w·L/2 + P·b²·(3a + b)/L³", reaction_a, Some("N"));
        ctx.step("R_B = w·L/2 + P·a²·(a + 3b)/L³", reaction_b, Some("N"));
        ctx.step("EI = E·I", ei, Some("N*m^2"));

        let xp = l - x;
        let y_udl = if w == 0.0 || x == 0.0 || xp == 0.0 {
            0.0
        } else {
            clean_zero(divide_by_rigidity(-w * x * x * xp * xp, 24.0, ei))
        };
        ctx.step("y_w = −w·x²·(L − x)² / (24·EI)", y_udl, Some("m"));

        let y_point = if x <= a {
            let y = if p == 0.0 || a == 0.0 || b == 0.0 || x == 0.0 {
                0.0
            } else {
                clean_zero(divide_by_rigidity(
                    -p * beta * beta * x * x * (3.0 * alpha * l - (3.0 * alpha + beta) * x),
                    6.0,
                    ei,
                ))
            };
            ctx.step(
                "y_P = −P·b²·x²·(3a·L − (3a + b)·x) / (6·L³·EI), x ≤ a",
                y,
                Some("m"),
            );
            y
        } else {
            let y = if p == 0.0 || a == 0.0 || b == 0.0 || xp == 0.0 {
                0.0
            } else {
                clean_zero(divide_by_rigidity(
                    -p * alpha * alpha * xp * xp * (3.0 * beta * l - (3.0 * beta + alpha) * xp),
                    6.0,
                    ei,
                ))
            };
            ctx.step(
                "y_P = −P·a²·(L − x)²·(3b·L − (3b + a)·(L − x)) / (6·L³·EI), x > a",
                y,
                Some("m"),
            );
            y
        };
        let deflection = clean_zero(y_udl + y_point);
        ctx.step("y = y_w + y_P", deflection, Some("m"));

        // Point loads right at a = 0 or a = L transfer straight into that fixed support without interior shear.
        let v_a_plus = clean_zero(
            r_w + if p == 0.0 || a == 0.0 || a >= l {
                0.0
            } else {
                p * beta * beta * (3.0 * alpha + beta)
            },
        );
        let extrema =
            smooth_span_extrema(l, w, p, a, v_a_plus, -reaction_moment_a, -reaction_moment_b);
        let (max_m, max_m_pos) = signed_extreme_moment(&extrema.moment_samples);

        check_all_finite(&[
            reaction_a,
            reaction_b,
            reaction_moment_a,
            reaction_moment_b,
            deflection,
            extrema.max_shear,
            extrema.max_pos_moment,
            max_m,
        ])?;

        ctx.step("|V|_max = max(|V(x)|)", extrema.max_shear, Some("N"));
        ctx.step("x_V", extrema.max_shear_pos, Some("m"));
        ctx.step(
            "M_pos,max = max(0, M(x))",
            extrema.max_pos_moment,
            Some("N*m"),
        );
        ctx.step("M_max = M(x_M) at greatest |M|", max_m, Some("N*m"));
        ctx.step("x_M", max_m_pos, Some("m"));

        Ok(Outputs::new()
            .with("reaction_a", reaction_a)
            .with("reaction_b", reaction_b)
            .with("reaction_moment_a", reaction_moment_a)
            .with("reaction_moment_b", reaction_moment_b)
            .with("deflection", deflection)
            .with("maximum_shear", extrema.max_shear)
            .with("maximum_shear_position", extrema.max_shear_pos)
            .with("maximum_positive_bending_moment", extrema.max_pos_moment)
            .with("maximum_bending_moment", max_m)
            .with("maximum_bending_moment_position", max_m_pos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ErrorCode, InputValue, Registry, Request};

    fn call_fixed(inputs: &[(&str, f64, &str)]) -> Result<crate::Response, crate::ErrorEnvelope> {
        let mut r = Registry::new();
        r.register(Box::new(FixedEndedBeam))
            .expect("valid fixed-ended descriptor");
        r.call(&Request {
            id: "structural.beam.fixed_ended".into(),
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
                ("reaction_moment_a", "N*m"),
                ("reaction_moment_b", "N*m"),
                ("deflection", "m"),
                ("maximum_shear", "N"),
                ("maximum_shear_position", "m"),
                ("maximum_positive_bending_moment", "N*m"),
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
    fn udl_and_center_point_load_closed_forms() {
        let (l, w, p, ei) = (6.0, 20_000.0, 120_000.0, 200e9 * 2e-4);
        let udl = call_fixed(&[
            ("span", l, "m"),
            ("udl", w, "N/m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 2e8, "mm^4"),
            ("position", 0.5 * l, "m"),
        ])
        .expect("udl");
        close(val(&udl, "reaction_a"), 0.5 * w * l);
        close(val(&udl, "reaction_b"), 0.5 * w * l);
        close(val(&udl, "reaction_moment_a"), w * l * l / 12.0);
        close(val(&udl, "reaction_moment_b"), w * l * l / 12.0);
        close(val(&udl, "deflection"), -w * l.powi(4) / (384.0 * ei));
        close(
            val(&udl, "maximum_positive_bending_moment"),
            w * l * l / 24.0,
        );
        close(val(&udl, "maximum_bending_moment"), -w * l * l / 12.0);
        close(val(&udl, "maximum_bending_moment_position"), 0.0);

        let center = call_fixed(&[
            ("span", l, "m"),
            ("point_load", p, "N"),
            ("point_load_position", 0.5 * l, "m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 2e8, "mm^4"),
            ("position", 0.5 * l, "m"),
        ])
        .expect("center p");
        close(val(&center, "reaction_a"), 0.5 * p);
        close(val(&center, "reaction_moment_a"), p * l / 8.0);
        close(val(&center, "deflection"), -p * l.powi(3) / (192.0 * ei));
        close(val(&center, "maximum_positive_bending_moment"), p * l / 8.0);
        // Tie between -PL/8 at 0, +PL/8 at L/2, -PL/8 at L selects smallest x = 0.
        close(val(&center, "maximum_bending_moment"), -p * l / 8.0);
        close(val(&center, "maximum_bending_moment_position"), 0.0);
    }

    #[test]
    fn offcenter_symmetry_continuity_and_support_load() {
        let (l, p, a, ei) = (6.0, 250_000.0, 2.0, 200e9 * 2e-4);
        let b = l - a;
        let left = call_fixed(&[
            ("span", l, "m"),
            ("point_load", p, "N"),
            ("point_load_position", a, "m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 2e8, "mm^4"),
            ("position", a, "m"),
        ])
        .expect("left");
        let right = call_fixed(&[
            ("span", l, "m"),
            ("point_load", p, "N"),
            ("point_load_position", l - a, "m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 2e8, "mm^4"),
            ("position", l - a, "m"),
        ])
        .expect("right");
        close(
            val(&left, "reaction_moment_a"),
            val(&right, "reaction_moment_b"),
        );
        close(val(&left, "reaction_a"), val(&right, "reaction_b"));
        close(
            val(&left, "deflection"),
            -p * a.powi(3) * b.powi(3) / (3.0 * l.powi(3) * ei),
        );
        close(val(&left, "deflection"), val(&right, "deflection"));

        let past_a = call_fixed(&[
            ("span", l, "m"),
            ("point_load", p, "N"),
            ("point_load_position", a, "m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 2e8, "mm^4"),
            ("position", a + 1e-12, "m"),
        ])
        .expect("past a");
        assert!((val(&left, "deflection") - val(&past_a, "deflection")).abs() <= 1e-12);

        // Zero deflections at fixed walls & direct-to-support point load at a = 0.
        let at_wall = call_fixed(&[
            ("span", 4.0, "m"),
            ("point_load", 1000.0, "N"),
            ("point_load_position", 0.0, "m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1e8, "mm^4"),
            ("position", 2.0, "m"),
        ])
        .expect("load at wall");
        close(val(&at_wall, "reaction_a"), 1000.0);
        close(val(&at_wall, "reaction_b"), 0.0);
        close(val(&at_wall, "reaction_moment_a"), 0.0);
        close(val(&at_wall, "maximum_shear"), 0.0);
        close(val(&at_wall, "deflection"), 0.0);

        // Extreme subnormal stiffness check
        let stiff = call_fixed(&[
            ("span", 1.0, "m"),
            ("udl", 1.0, "N/m"),
            ("elastic_modulus", 1e307, "Pa"),
            ("second_moment", 1.0, "m^4"),
            ("position", 0.5, "m"),
        ])
        .expect("subnormal");
        assert!(val(&stiff, "deflection").is_subnormal());
        let expected = (-1.0 / 384.0) / 1e307;
        assert!((val(&stiff, "deflection") / expected - 1.0).abs() < 1e-12);

        // Bad domain error check
        let bad = call_fixed(&[
            ("span", 4.0, "m"),
            ("elastic_modulus", 200.0, "GPa"),
            ("second_moment", 1e8, "mm^4"),
            ("position", 5.0, "m"),
        ])
        .expect_err("beyond span");
        assert_eq!(bad.0[0].code, ErrorCode::OutOfDomain);
    }

    #[test]
    fn extreme_point_load_at_either_fixed_wall_preserves_interior_shear_and_moment() {
        for (a, exp_ra, exp_rb) in [(0.0, 1e18 + 24.0, 24.0), (4.0, 24.0, 1e18 + 24.0)] {
            let r = call_fixed(&[
                ("span", 4.0, "m"),
                ("udl", 12.0, "N/m"),
                ("point_load", 1e18, "N"),
                ("point_load_position", a, "m"),
                ("elastic_modulus", 200.0, "GPa"),
                ("second_moment", 1e8, "mm^4"),
                ("position", 2.0, "m"),
            ])
            .expect("extreme wall load");
            close(val(&r, "reaction_a"), exp_ra);
            close(val(&r, "reaction_b"), exp_rb);
            close(val(&r, "reaction_moment_a"), 16.0);
            close(val(&r, "reaction_moment_b"), 16.0);
            close(val(&r, "maximum_shear"), 24.0);
            close(val(&r, "maximum_positive_bending_moment"), 8.0);
            close(val(&r, "maximum_bending_moment"), -16.0);
        }
    }
}
