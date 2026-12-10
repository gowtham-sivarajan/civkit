// Provenance: Google Gemini (runtime model ID unavailable) · first drafted 2026-12-09 17:50 IST · last edited 2026-12-10 18:55 IST by Google Gemini (runtime model ID unavailable)

//! Stage 4 beam: Euler–Bernoulli continuous multi-span beam (`structural.beam.continuous` v1, ADR 0020).

use super::{
    FORCE, FORCE_PER_LENGTH, LENGTH, MOMENT, PRESSURE, SECOND_MOMENT, check_all_finite, clean_zero,
    signed_extreme_moment, smooth_span_extrema, validate_rigidity,
};
use crate::{
    CalcError, Calculation, Context, Descriptor, ErrorCode, Group, InputKind, InputSpec, Inputs,
    ListLength, OutputKind, OutputSpec, Outputs, Range,
};
use civkit_units::Dimension;
use std::sync::LazyLock;

const SPANS: &str = "spans";
const SPAN: &str = "span";
const SUPPORT: &str = "support";
const PINNED: &str = "pinned";
const FIXED: &str = "fixed";

/// Continuous multi-span prismatic-per-span beam solved by 1D Euler–Bernoulli matrix stiffness.
#[derive(Debug, Default)]
pub struct ContinuousBeam;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SupportCondition {
    Pinned,
    Fixed,
}

impl SupportCondition {
    fn parse(value: &str) -> Result<Self, CalcError> {
        match value {
            PINNED => Ok(Self::Pinned),
            FIXED => Ok(Self::Fixed),
            other => Err(CalcError::internal(format!(
                "unknown support condition '{other}' reached compute()"
            ))),
        }
    }
}

fn support_choice(name: &str, end_label: &str) -> InputSpec {
    InputSpec {
        name: name.into(),
        description: format!(
            "Boundary condition at the {end_label}: `{PINNED}` (free rotation, zero bending moment) or \
             `{FIXED}` (zero rotation, resisting wall moment). Required; no default."
        ),
        required: true,
        kind: InputKind::Choice,
        choices: vec![PINNED.into(), FIXED.into()],
        ..Default::default()
    }
}

fn span_list_input(
    name: &str,
    description: &str,
    dimension: Dimension,
    si: &str,
    display: &str,
    domain: Range,
) -> InputSpec {
    InputSpec {
        name: name.into(),
        description: description.into(),
        dimension,
        si_unit: Some(si.into()),
        display_unit: Some(display.into()),
        required: true,
        domain,
        kind: InputKind::List,
        group: Some(SPANS.into()),
        ..Default::default()
    }
}

fn support_list_output(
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
        kind: OutputKind::List,
        length: Some(ListLength {
            group: SPANS.into(),
            offset: 1,
            item: SUPPORT.into(),
        }),
    }
}

fn span_list_output(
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
        kind: OutputKind::List,
        length: Some(ListLength {
            group: SPANS.into(),
            offset: 0,
            item: SPAN.into(),
        }),
    }
}

static CONTINUOUS_BEAM: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "structural.beam.continuous".into(),
    version: 1,
    title: "Continuous multi-span beam: support reactions, moments, span shear and moment extrema".into(),
    summary: "An indeterminate continuous beam with N ≥ 2 spans on N + 1 non-settling supports, with `pinned` \
              or `fixed` outer end conditions. Each span carries its own length, second moment of area, full-span \
              downward UDL w_k (0 if unloaded), and optional point load P_k (0 if none) at distance a_k from the \
              span's left support. Solved with the Euler–Bernoulli rotational stiffness matrix and Thomas \
              tridiagonal elimination. Returns per-support upward reactions and internal bending moments, per-span \
              shear and sagging-moment peaks, and global shear/moment extrema."
        .into(),
    inputs: vec![
        support_choice("left_support", "outer left support (support 1)"),
        support_choice("right_support", "outer right support (support N + 1)"),
        super::input(super::In {
            name: "elastic_modulus",
            description: "Young's modulus E shared by all beam spans",
            dimension: PRESSURE,
            si: "Pa",
            display: "GPa",
            required: true,
            default: None,
            domain: Range::greater_than(0.0),
        }),
        span_list_input(
            "lengths",
            "Length L_k of each span from left to right",
            LENGTH,
            "m",
            "m",
            Range::greater_than(0.0),
        ),
        span_list_input(
            "second_moments",
            "Second moment of area I_k of each span",
            SECOND_MOMENT,
            "m^4",
            "mm^4",
            Range::greater_than(0.0),
        ),
        span_list_input(
            "udls",
            "Full-span downward uniformly distributed load w_k on each span (0 for none)",
            FORCE_PER_LENGTH,
            "N/m",
            "kN/m",
            Range::at_least(0.0),
        ),
        span_list_input(
            "point_loads",
            "Concentrated downward point load P_k on each span (0 for none)",
            FORCE,
            "N",
            "kN",
            Range::at_least(0.0),
        ),
        span_list_input(
            "point_load_positions",
            "Distance a_k of point load P_k from the left support of span k (0 ≤ a_k ≤ L_k; 0 when P_k = 0)",
            LENGTH,
            "m",
            "m",
            Range::at_least(0.0),
        ),
    ],
    groups: vec![Group {
        name: SPANS.into(),
        item: SPAN.into(),
        min_len: 2,
        description: "Beam spans ordered from left to right. Span k lies between support k and support k + 1."
            .into(),
    }],
    outputs: vec![
        support_list_output(
            "support_reactions",
            "Upward vertical reaction at each support 1..N+1 (negative indicates uplift)",
            FORCE,
            "N",
            "kN",
        ),
        support_list_output(
            "support_moments",
            "Internal bending moment at each support 1..N+1 (sagging positive, hogging negative; 0 at pinned ends)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        span_list_output(
            "span_maximum_shears",
            "Maximum absolute internal shear force |V| within each span",
            FORCE,
            "N",
            "kN",
        ),
        span_list_output(
            "span_maximum_positive_moments",
            "Peak positive (sagging) bending moment within each span (0 when hogging throughout)",
            MOMENT,
            "N*m",
            "kN*m",
        ),
        super::output(
            "maximum_shear",
            "Global maximum absolute internal shear force across all spans",
            FORCE,
            "N",
            "kN",
        ),
        super::output(
            "maximum_bending_moment",
            "Global signed internal bending moment at the station of greatest |M| across all supports and spans",
            MOMENT,
            "N*m",
            "kN*m",
        ),
    ],
    references: vec![
        "F. Udoeyo, Structural Analysis (Temple University, 2020), Examples 10.4, 11.1, and 12.2: continuous \
         beams with pinned and fixed exterior supports and varying span stiffnesses I_k. CC BY-NC-ND 4.0."
            .into(),
    ],
    assumptions: vec![
        "Euler–Bernoulli beam theory: small deflections, plane sections remain plane, shear deformation ignored."
            .into(),
        "Each span k is prismatic (constant E·I_k) and continuous over N + 1 rigid, non-settling supports.".into(),
        "Applied loads act vertically downward; support reactions are positive upward and internal bending moment \
         is positive when sagging."
            .into(),
        super::super::NO_VALIDITY_RANGE.into(),
    ],
    validity: Vec::new(),
    examples: vec![
        "tests/reference/structural.beam.continuous/udoeyo-ex10-4.json".into(),
        "tests/reference/structural.beam.continuous/udoeyo-ex11-1.json".into(),
        "tests/reference/structural.beam.continuous/udoeyo-ex12-2.json".into(),
    ],
}
});

struct SpanFem {
    fem_l: f64,
    fem_r: f64,
    k_raw: f64,
}

impl Calculation for ContinuousBeam {
    fn descriptor(&self) -> &Descriptor {
        &CONTINUOUS_BEAM
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let left_str = inputs.choice("left_support")?;
        let right_str = inputs.choice("right_support")?;
        let left = SupportCondition::parse(left_str)?;
        let right = SupportCondition::parse(right_str)?;
        // Required choices must appear first in declaration order before any numeric trace step (D-23).
        ctx.choice("left_support", left_str);
        ctx.choice("right_support", right_str);

        let e = inputs.require("elastic_modulus")?;
        let lengths = inputs.list("lengths")?;
        let second_moments = inputs.list("second_moments")?;
        let udls = inputs.list("udls")?;
        let point_loads = inputs.list("point_loads")?;
        let positions = inputs.list("point_load_positions")?;

        let n = lengths.len();
        if n < 2
            || second_moments.len() != n
            || udls.len() != n
            || point_loads.len() != n
            || positions.len() != n
        {
            return Err(CalcError::internal(
                "continuous beam span lists differ in length or have fewer than 2 spans",
            ));
        }

        let mut spans = Vec::with_capacity(n);
        let mut c_scale = 0.0_f64;
        for k in 0..n {
            let l_k = lengths[k];
            let i_k = second_moments[k];
            let w_k = udls[k];
            let p_k = point_loads[k];
            let a_k = positions[k];
            if a_k > l_k {
                let mut err = CalcError::for_input(
                    ErrorCode::OutOfDomain,
                    "point_load_positions",
                    format!(
                        "{SPAN} {}: point_load_position {a_k} m exceeds span length {l_k} m",
                        k + 1
                    ),
                );
                err.index = Some(k);
                return Err(err);
            }
            let _ei = validate_rigidity(e, i_k, Some(k))?;
            let k_raw = i_k / l_k;
            if !k_raw.is_finite() || k_raw <= 0.0 {
                let mut err = CalcError::for_input(
                    ErrorCode::OutOfDomain,
                    "second_moments",
                    format!(
                        "{SPAN} {}: stiffness ratio I/L is outside the numeric range",
                        k + 1
                    ),
                );
                err.index = Some(k);
                return Err(err);
            }
            if k_raw > c_scale {
                c_scale = k_raw;
            }
            let b_k = l_k - a_k;
            let alpha = a_k / l_k;
            let beta = b_k / l_k;
            let fem_w = if w_k == 0.0 {
                0.0
            } else {
                w_k * l_k * l_k / 12.0
            };
            let fem_l = fem_w
                + if p_k == 0.0 {
                    0.0
                } else {
                    p_k * a_k * beta * beta
                };
            let fem_r = -(fem_w
                + if p_k == 0.0 {
                    0.0
                } else {
                    p_k * alpha * alpha * b_k
                });
            spans.push(SpanFem {
                fem_l,
                fem_r,
                k_raw,
            });
        }

        // Assemble tridiagonal rotational system normalized by `E * c_scale` (unconditionally SPD).
        let m = n + 1;
        let mut sub = vec![0.0; m];
        let mut diag = vec![0.0; m];
        let mut sup = vec![0.0; m];
        let mut rhs = vec![0.0; m];

        for (k, sp) in spans.iter().enumerate() {
            let rel = sp.k_raw / c_scale;
            diag[k] += 4.0 * rel;
            sup[k] += 2.0 * rel;
            sub[k + 1] += 2.0 * rel;
            diag[k + 1] += 4.0 * rel;
            rhs[k] -= sp.fem_l;
            rhs[k + 1] -= sp.fem_r;
        }
        if left == SupportCondition::Fixed {
            diag[0] = 1.0;
            sup[0] = 0.0;
            rhs[0] = 0.0;
            sub[1] = 0.0;
        }
        if right == SupportCondition::Fixed {
            diag[n] = 1.0;
            sub[n] = 0.0;
            rhs[n] = 0.0;
            sup[n - 1] = 0.0;
        }

        // Thomas tridiagonal forward sweep + back substitution in O(N).
        for j in 1..m {
            let factor = sub[j] / diag[j - 1];
            diag[j] -= factor * sup[j - 1];
            rhs[j] -= factor * rhs[j - 1];
        }
        let mut theta = vec![0.0; m];
        theta[n] = rhs[n] / diag[n];
        for j in (0..n).rev() {
            theta[j] = (rhs[j] - sup[j] * theta[j + 1]) / diag[j];
        }

        let mut reactions = vec![0.0; m];
        let mut support_moments = vec![0.0; m];
        let mut span_shears = Vec::with_capacity(n);
        let mut span_pos_moments = Vec::with_capacity(n);
        let mut all_moment_samples = Vec::with_capacity(m + 2 * n);

        for (k, sp) in spans.iter().enumerate() {
            let l_k = lengths[k];
            let w_k = udls[k];
            let p_k = point_loads[k];
            let a_k = positions[k];
            let rel = sp.k_raw / c_scale;

            let mut m_end_l = rel * (4.0 * theta[k] + 2.0 * theta[k + 1]) + sp.fem_l;
            let mut m_end_r = rel * (2.0 * theta[k] + 4.0 * theta[k + 1]) + sp.fem_r;
            if k == 0 && left == SupportCondition::Pinned {
                m_end_l = 0.0;
            }
            if k + 1 == n && right == SupportCondition::Pinned {
                m_end_r = 0.0;
            }

            let m_left = clean_zero(-m_end_l);
            let m_right = clean_zero(m_end_r);
            if k == 0 {
                support_moments[0] = m_left;
                all_moment_samples.push((0.0, m_left));
            }
            support_moments[k + 1] = m_right;
            all_moment_samples.push(((k + 1) as f64, m_right));

            let b_k = l_k - a_k;
            let v_w_half = if w_k == 0.0 { 0.0 } else { 0.5 * w_k * l_k };
            let v_p_left = if p_k == 0.0 { 0.0 } else { p_k * (b_k / l_k) };
            let v_p_right = if p_k == 0.0 { 0.0 } else { p_k * (a_k / l_k) };
            let v_end = (m_end_l + m_end_r) / l_k;
            let v_left = v_w_half + v_p_left + v_end;
            let v_right = v_w_half + v_p_right - v_end;
            reactions[k] += v_left;
            reactions[k + 1] += v_right;

            // Point loads at a_k = 0 or a_k = L_k transfer straight into the adjacent support.
            let v_left_internal = v_w_half
                + (if a_k == 0.0 || a_k >= l_k {
                    0.0
                } else {
                    v_p_left
                })
                + v_end;
            let extrema = smooth_span_extrema(l_k, w_k, p_k, a_k, v_left_internal, m_left, m_right);
            span_shears.push(extrema.max_shear);
            span_pos_moments.push(extrema.max_pos_moment);
            all_moment_samples.push((k as f64 + 0.5, extrema.max_pos_moment));
        }

        for r in &mut reactions {
            *r = clean_zero(*r);
        }
        let max_shear = clean_zero(span_shears.iter().copied().fold(0.0_f64, f64::max));
        let (max_m, _) = signed_extreme_moment(&all_moment_samples);

        check_all_finite(&reactions)?;
        check_all_finite(&support_moments)?;
        check_all_finite(&span_shears)?;
        check_all_finite(&span_pos_moments)?;
        check_all_finite(&[max_shear, max_m])?;

        for j in 0..m {
            ctx.step_item(
                SUPPORT,
                j,
                "R = support vertical reaction",
                reactions[j],
                Some("N"),
            );
            ctx.step_item(
                SUPPORT,
                j,
                "M = support bending moment",
                support_moments[j],
                Some("N*m"),
            );
        }
        for k in 0..n {
            ctx.step_item(SPAN, k, "|V|_max = max(|V(x)|)", span_shears[k], Some("N"));
            ctx.step_item(
                SPAN,
                k,
                "M_pos,max = max(0, M(x))",
                span_pos_moments[k],
                Some("N*m"),
            );
        }
        ctx.step("|V|_max = max_k |V_k|_max", max_shear, Some("N"));
        ctx.step("M_max = signed extreme bending moment", max_m, Some("N*m"));

        Ok(Outputs::new()
            .with_list("support_reactions", reactions)
            .with_list("support_moments", support_moments)
            .with_list("span_maximum_shears", span_shears)
            .with_list("span_maximum_positive_moments", span_pos_moments)
            .with("maximum_shear", max_shear)
            .with("maximum_bending_moment", max_m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InputValue, Registry, Request};

    struct ContReq<'a> {
        left: &'a str,
        right: &'a str,
        lengths: &'a [f64],
        second_moments: &'a [f64],
        udls: &'a [f64],
        point_loads: &'a [f64],
        positions: &'a [f64],
    }

    fn call_cont(req: &ContReq<'_>) -> Result<crate::Response, crate::ErrorEnvelope> {
        let mut r = Registry::new();
        r.register(Box::new(ContinuousBeam))
            .expect("valid continuous descriptor");
        let list = |vals: &[f64], unit: &str| InputValue {
            value: serde_json::json!(vals),
            unit: Some(unit.to_owned()),
            negative: None,
        };
        let choice = |val: &str| InputValue {
            value: serde_json::json!(val),
            unit: None,
            negative: None,
        };
        r.call(&Request {
            id: "structural.beam.continuous".into(),
            version: Some(1),
            inputs: [
                ("left_support".to_owned(), choice(req.left)),
                ("right_support".to_owned(), choice(req.right)),
                (
                    "elastic_modulus".to_owned(),
                    InputValue {
                        unit: Some("GPa".into()),
                        ..InputValue::number(200.0)
                    },
                ),
                ("lengths".to_owned(), list(req.lengths, "m")),
                ("second_moments".to_owned(), list(req.second_moments, "m^4")),
                ("udls".to_owned(), list(req.udls, "N/m")),
                ("point_loads".to_owned(), list(req.point_loads, "N")),
                ("point_load_positions".to_owned(), list(req.positions, "m")),
            ]
            .into_iter()
            .collect(),
            output_units: [
                ("support_reactions", "N"),
                ("support_moments", "N*m"),
                ("span_maximum_shears", "N"),
                ("span_maximum_positive_moments", "N*m"),
                ("maximum_shear", "N"),
                ("maximum_bending_moment", "N*m"),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        })
    }

    fn list_out(r: &crate::Response, k: &str) -> Vec<f64> {
        r.outputs[k].value.as_list().expect("list").to_vec()
    }

    fn scalar_out(r: &crate::Response, k: &str) -> f64 {
        r.outputs[k].value.as_scalar().expect("scalar")
    }

    fn close_slice(got: &[f64], expected: &[f64]) {
        assert_eq!(got.len(), expected.len());
        for (g, e) in got.iter().zip(expected) {
            let scale = e.abs().max(1.0);
            assert!((g - e).abs() <= 1e-10 * scale, "got {g}, expected {e}");
        }
    }

    #[test]
    fn udoeyo_examples_10_4_11_1_and_12_2() {
        // Ex 10.4: 2 equal 5 m spans, pinned outer ends, w = 20 kN/m.
        let r10 = call_cont(&ContReq {
            left: PINNED,
            right: PINNED,
            lengths: &[5.0, 5.0],
            second_moments: &[1e-4, 1e-4],
            udls: &[20_000.0, 20_000.0],
            point_loads: &[0.0, 0.0],
            positions: &[0.0, 0.0],
        })
        .expect("ex 10.4");
        close_slice(
            &list_out(&r10, "support_reactions"),
            &[37_500.0, 125_000.0, 37_500.0],
        );
        close_slice(&list_out(&r10, "support_moments"), &[0.0, -62_500.0, 0.0]);
        close_slice(
            &list_out(&r10, "span_maximum_shears"),
            &[62_500.0, 62_500.0],
        );
        assert!((scalar_out(&r10, "maximum_bending_moment") + 62_500.0).abs() <= 1e-8);

        // Ex 11.1: 2 equal 4 m spans, fixed outer ends, w_1 = 65 kN/m, w_2 = 35 kN/m.
        let r11 = call_cont(&ContReq {
            left: FIXED,
            right: FIXED,
            lengths: &[4.0, 4.0],
            second_moments: &[1e-4, 1e-4],
            udls: &[65_000.0, 35_000.0],
            point_loads: &[0.0, 0.0],
            positions: &[0.0, 0.0],
        })
        .expect("ex 11.1");
        close_slice(
            &list_out(&r11, "support_reactions"),
            &[137_500.0, 200_000.0, 62_500.0],
        );
        close_slice(
            &list_out(&r11, "support_moments"),
            &[
                -96_666.666_666_666_67,
                -66_666.666_666_666_67,
                -36_666.666_666_666_67,
            ],
        );

        // Ex 12.2: unequal I (1.5 I, I) with span-1 UDL 20 kN/m and span-2 midspan P = 20 kN.
        let r12 = call_cont(&ContReq {
            left: PINNED,
            right: PINNED,
            lengths: &[3.0, 3.0],
            second_moments: &[1.5e-4, 1e-4],
            udls: &[20_000.0, 0.0],
            point_loads: &[0.0, 20_000.0],
            positions: &[0.0, 1.5],
        })
        .expect("ex 12.2");
        close_slice(
            &list_out(&r12, "support_reactions"),
            &[24_750.0, 50_500.0, 4_750.0],
        );
        close_slice(&list_out(&r12, "support_moments"), &[0.0, -15_750.0, 0.0]);
        close_slice(
            &list_out(&r12, "span_maximum_shears"),
            &[35_250.0, 15_250.0],
        );
        close_slice(
            &list_out(&r12, "span_maximum_positive_moments"),
            &[15_314.062_5, 7_125.0],
        );
    }

    #[test]
    fn many_spans_symmetry_and_indexed_position_error() {
        // 5 equal symmetric spans with fixed outer ends should be perfectly mirror-symmetric.
        let r = call_cont(&ContReq {
            left: FIXED,
            right: FIXED,
            lengths: &[4.0, 4.0, 4.0, 4.0, 4.0],
            second_moments: &[1e-4; 5],
            udls: &[10_000.0; 5],
            point_loads: &[0.0; 5],
            positions: &[0.0; 5],
        })
        .expect("5 spans");
        let reacts = list_out(&r, "support_reactions");
        let moms = list_out(&r, "support_moments");
        assert_eq!(reacts.len(), 6);
        assert_eq!(moms.len(), 6);
        for j in 0..3 {
            close_slice(&[reacts[j]], &[reacts[5 - j]]);
            close_slice(&[moms[j]], &[moms[5 - j]]);
        }
        // Notice uniform equal fixed-ended spans under identical UDL have identically theta_j = 0, so every
        // support moment equals -wL^2/12 identically!
        for m in moms {
            close_slice(&[m], &[-10_000.0 * 16.0 / 12.0]);
        }

        // Trace starts with left_support and right_support choices (D-23).
        assert_eq!(r.trace[0].choice.as_deref(), Some(FIXED));
        assert_eq!(r.trace[1].choice.as_deref(), Some(FIXED));

        // Out-of-range point_load_position reports item index cleanly.
        let err = call_cont(&ContReq {
            left: PINNED,
            right: PINNED,
            lengths: &[4.0, 3.0],
            second_moments: &[1e-4, 1e-4],
            udls: &[10_000.0, 0.0],
            point_loads: &[0.0, 5_000.0],
            positions: &[0.0, 3.5],
        })
        .expect_err("a_2 > L_2");
        assert_eq!(err.0[0].code, ErrorCode::OutOfDomain);
        assert_eq!(err.0[0].input.as_deref(), Some("point_load_positions"));
        assert_eq!(err.0[0].index, Some(1));
    }

    #[test]
    fn extreme_point_load_at_support_preserves_reactions_shear_and_moment() {
        let cases = [
            ([1e18, 0.0], [0.0, 0.0], [1e18 + 18.0, 60.0, 18.0]),
            ([1e18, 0.0], [4.0, 0.0], [18.0, 1e18 + 60.0, 18.0]),
            ([0.0, 1e18], [0.0, 4.0], [18.0, 60.0, 1e18 + 18.0]),
        ];
        for (loads, positions, exp_reactions) in cases {
            let r = call_cont(&ContReq {
                left: PINNED,
                right: PINNED,
                lengths: &[4.0, 4.0],
                second_moments: &[1e-4, 1e-4],
                udls: &[12.0, 12.0],
                point_loads: &loads,
                positions: &positions,
            })
            .expect("extreme support point load");
            close_slice(&list_out(&r, "support_reactions"), &exp_reactions);
            close_slice(&list_out(&r, "support_moments"), &[0.0, -24.0, 0.0]);
            close_slice(&list_out(&r, "span_maximum_shears"), &[30.0, 30.0]);
            close_slice(
                &list_out(&r, "span_maximum_positive_moments"),
                &[13.5, 13.5],
            );
        }
    }
}
