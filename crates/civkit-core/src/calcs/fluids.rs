// Provenance: Claude Opus 5.5 (claude-opus-5-5) · first drafted 2026-11-25 19:15 IST · last edited by OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), 2026-12-02 22:13 IST.

//! Fluids calculations (D-20, ADR 0009).
//!
//! `fluids.open_channel.manning_trapezoidal` — Manning's equation for a trapezoidal channel with a known
//! depth, and `fluids.open_channel.manning_normal_depth`, which solves the same trapezoidal channel for depth.
//! Circular pipes and other sections are not included here.

use crate::{
    CalcError, Calculation, Context, Descriptor, ErrorCode, InputSpec, Inputs, OutputSpec, Outputs,
    Range,
};
use civkit_units::Dimension;
use std::sync::LazyLock;

const LENGTH: Dimension = Dimension::LENGTH;

fn input(
    name: &str,
    description: &str,
    dimension: Dimension,
    si_unit: Option<&str>,
    domain: Range,
) -> InputSpec {
    InputSpec {
        name: name.into(),
        description: description.into(),
        dimension,
        si_unit: si_unit.map(Into::into),
        display_unit: si_unit.map(Into::into),
        required: true,
        default: None,
        accepts_bearing: false,
        domain,
        ..Default::default() // scalar input: no list, group or choices (D-23)
    }
}

fn output(name: &str, description: &str, dimension: Dimension, si_unit: &str) -> OutputSpec {
    OutputSpec {
        name: name.into(),
        description: description.into(),
        dimension,
        si_unit: Some(si_unit.into()),
        display_unit: Some(si_unit.into()),
        ..Default::default() // scalar output (D-23)
    }
}

#[derive(Clone, Copy)]
struct ChannelSection {
    area: f64,
    perimeter: f64,
    hydraulic_radius: f64,
}

fn channel_section(b: f64, z: f64, y: f64) -> Result<ChannelSection, CalcError> {
    if b == 0.0 && z == 0.0 {
        return Err(CalcError::for_input(
            ErrorCode::OutOfDomain,
            "bottom_width",
            "a bottom width of 0 with vertical sides (side_slope 0) is not a channel",
        ));
    }
    let area = (b + z * y) * y;
    let perimeter = b + 2.0 * y.hypot(y * z);
    let hydraulic_radius = area / perimeter;
    if [area, perimeter, hydraulic_radius]
        .into_iter()
        .any(|value| !value.is_finite() || value <= 0.0)
    {
        return Err(CalcError::new(
            ErrorCode::OutOfDomain,
            "the channel geometry is outside the numeric range of the calculation",
        ));
    }
    Ok(ChannelSection {
        area,
        perimeter,
        hydraulic_radius,
    })
}

fn manning_velocity(section: ChannelSection, n: f64, slope: f64) -> Option<f64> {
    let velocity = section.hydraulic_radius.powf(2.0 / 3.0) * slope.sqrt() / n;
    (velocity.is_finite() && velocity > 0.0).then_some(velocity)
}

fn manning_discharge(b: f64, z: f64, y: f64, n: f64, slope: f64) -> Option<f64> {
    let section = channel_section(b, z, y).ok()?;
    let velocity = manning_velocity(section, n, slope)?;
    let discharge = velocity * section.area;
    (discharge.is_finite() && discharge > 0.0).then_some(discharge)
}

/// Manning's equation, trapezoidal channel with known depth (SI form).
#[derive(Debug, Default)]
pub struct ManningTrapezoidal;

static MANNING: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "fluids.open_channel.manning_trapezoidal".into(),
    version: 1,
    title: "Manning's equation, trapezoidal channel with known depth".into(),
    summary: "Flow area, wetted perimeter, hydraulic radius, mean velocity and discharge of uniform flow in a \
              trapezoidal channel at a given depth: A = (B + z·y)·y, P = B + 2y·√(1 + z²), R = A/P, \
              V = (1/n)·R^(2/3)·S^(1/2), Q = V·A. A rectangle (z = 0) and a triangle (B = 0) are special cases."
        .into(),
    inputs: vec![
        input(
            "bottom_width",
            "Bottom width B",
            LENGTH,
            Some("m"),
            Range::at_least(0.0),
        ),
        input(
            "side_slope",
            "Side slope z, horizontal per 1 vertical (1V:zH), the same on both sides",
            Dimension::DIMENSIONLESS,
            None,
            Range::at_least(0.0),
        ),
        input(
            "depth",
            "Flow depth y, measured vertically from the bed",
            LENGTH,
            Some("m"),
            Range::greater_than(0.0),
        ),
        input(
            "manning_n",
            "Manning roughness coefficient n for the SI form of the equation",
            Dimension::DIMENSIONLESS,
            None,
            Range::greater_than(0.0),
        ),
        input(
            "bed_slope",
            "Longitudinal bed slope S (energy slope for uniform flow), e.g. 0.002 or 0.2 %",
            Dimension::DIMENSIONLESS,
            None,
            Range::greater_than(0.0),
        ),
    ],
    outputs: vec![
        output("area", "Flow area A", Dimension::AREA, "m^2"),
        output("wetted_perimeter", "Wetted perimeter P", LENGTH, "m"),
        output("hydraulic_radius", "Hydraulic radius R = A/P", LENGTH, "m"),
        output("velocity", "Mean velocity V", Dimension::new(1, 0, -1, 0), "m/s"),
        output("discharge", "Discharge Q = V·A", Dimension::new(3, 0, -1, 0), "m^3/s"),
    ],
    references: vec![
        "FHWA, Introduction to Highway Hydraulics, HDS-4 (1997, metric), chapter 4 (open channel flow), \
         Manning's equation; Examples 4.1 and 4.2 (§4.3). Public domain."
            .into(),
    ],
    assumptions: vec![
        "Steady, uniform flow: the bed slope equals the energy slope.".into(),
        "Prismatic trapezoidal section with equal side slopes; the depth is given, not solved for.".into(),
        "SI form of Manning's equation (k = 1). n is the SI coefficient, entered as a plain number; \
         inputs in other length units are converted to metres first, so the result does not depend on them."
            .into(),
        super::NO_VALIDITY_RANGE.into(),
    ],
    validity: Vec::new(),
    examples: vec![
        "tests/reference/fluids.open_channel.manning_trapezoidal/hds4-ex4-1.json".into(),
        "tests/reference/fluids.open_channel.manning_trapezoidal/hds4-ex4-2.json".into(),
    ],
    ..Default::default() // no list groups (D-23)
}
});

impl Calculation for ManningTrapezoidal {
    fn descriptor(&self) -> &Descriptor {
        &MANNING
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let b = inputs.require("bottom_width")?;
        let z = inputs.require("side_slope")?;
        let y = inputs.require("depth")?;
        let n = inputs.require("manning_n")?;
        let s = inputs.require("bed_slope")?;
        let section = channel_section(b, z, y)?;
        let area = section.area;
        let perimeter = section.perimeter;
        let radius = section.hydraulic_radius;
        let velocity = manning_velocity(section, n, s).ok_or_else(|| {
            CalcError::new(
                ErrorCode::OutOfDomain,
                "the flow is outside the numeric range of the calculation",
            )
        })?;
        let discharge = velocity * area;
        if !discharge.is_finite() || discharge <= 0.0 {
            return Err(CalcError::new(
                ErrorCode::OutOfDomain,
                "the channel geometry or flow is outside the numeric range of the calculation",
            ));
        }
        ctx.step("A = (B + z·y)·y", area, Some("m^2"));
        ctx.step("P = B + 2·y·√(1 + z²)", perimeter, Some("m"));
        ctx.step("R = A / P", radius, Some("m"));
        ctx.step("V = (1/n)·R^(2/3)·S^(1/2)", velocity, Some("m/s"));
        ctx.step("Q = V·A", discharge, Some("m^3/s"));

        Ok(Outputs::new()
            .with("area", area)
            .with("wetted_perimeter", perimeter)
            .with("hydraulic_radius", radius)
            .with("velocity", velocity)
            .with("discharge", discharge))
    }
}

/// Manning normal depth for a trapezoidal channel with a specified discharge.
#[derive(Debug, Default)]
pub struct ManningNormalDepth;

static NORMAL_DEPTH: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "fluids.open_channel.manning_normal_depth".into(),
    version: 1,
    title: "Manning normal depth, trapezoidal channel".into(),
    summary: "Solves Manning's equation for the depth y that carries a specified discharge in a prismatic trapezoidal channel. Uses A = (B + z·y)·y, P = B + 2y·√(1 + z²), R = A/P, V = (1/n)·R^(2/3)·S^(1/2), and Q = V·A. A rectangle (z = 0) and a triangle (B = 0) are special cases.".into(),
    inputs: vec![
        input("bottom_width", "Bottom width B", LENGTH, Some("m"), Range::at_least(0.0)),
        input("side_slope", "Side slope z, horizontal per 1 vertical (1V:zH), the same on both sides", Dimension::DIMENSIONLESS, None, Range::at_least(0.0)),
        input("target_discharge", "Target discharge Q", Dimension::new(3, 0, -1, 0), Some("m^3/s"), Range::greater_than(0.0)),
        input("manning_n", "Manning roughness coefficient n for the SI form of the equation", Dimension::DIMENSIONLESS, None, Range::greater_than(0.0)),
        input("bed_slope", "Longitudinal bed slope S (energy slope for uniform flow)", Dimension::DIMENSIONLESS, None, Range::greater_than(0.0)),
    ],
    outputs: vec![
        output("normal_depth", "Normal depth y", LENGTH, "m"),
        output("area", "Flow area A", Dimension::AREA, "m^2"),
        output("wetted_perimeter", "Wetted perimeter P", LENGTH, "m"),
        output("hydraulic_radius", "Hydraulic radius R = A/P", LENGTH, "m"),
        output("velocity", "Mean velocity V", Dimension::new(1, 0, -1, 0), "m/s"),
        output("discharge", "Discharge at the solved depth Q = V·A", Dimension::new(3, 0, -1, 0), "m^3/s"),
    ],
    references: vec![
        "FHWA, Introduction to Highway Hydraulics, HDS-4 (1997, metric), §4.3, Example 4.2. The published trial-depth calculation is inverted using its rounded discharge. Public domain.".into(),
        "USACE, HEC-RAS Hydraulic Reference Manual, uniform flow computations: normal depth is found iteratively from Manning's equation.".into(),
    ],
    assumptions: vec![
        "Steady, uniform flow: the bed slope equals the energy slope.".into(),
        "Prismatic trapezoidal section with equal side slopes; the channel carries the specified positive discharge.".into(),
        "SI form of Manning's equation (k = 1). n is the SI coefficient, entered as a plain number; lengths are converted to metres before solving.".into(),
        "The depth is solved by bracketing and bisection until the relative depth interval is at most 1e-12, subject to floating-point resolution.".into(),
        super::NO_VALIDITY_RANGE.into(),
    ],
    examples: vec!["tests/reference/fluids.open_channel.manning_normal_depth/hds4-ex4-2-inverse.json".into()],
    ..Default::default()
}
});

impl Calculation for ManningNormalDepth {
    fn descriptor(&self) -> &Descriptor {
        &NORMAL_DEPTH
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let b = inputs.require("bottom_width")?;
        let z = inputs.require("side_slope")?;
        let target = inputs.require("target_discharge")?;
        let n = inputs.require("manning_n")?;
        let slope = inputs.require("bed_slope")?;
        if b == 0.0 && z == 0.0 {
            return Err(CalcError::for_input(
                ErrorCode::OutOfDomain,
                "bottom_width",
                "a bottom width of 0 with vertical sides (side_slope 0) is not a channel",
            ));
        }

        let mut low = 0.0;
        let mut high = 1.0;
        let mut bracketed = false;
        for _ in 0..=1024 {
            if manning_discharge(b, z, high, n, slope).is_none_or(|q| q >= target) {
                bracketed = true;
                break;
            }
            low = high;
            high *= 2.0;
            if !high.is_finite() {
                break;
            }
        }
        if !bracketed {
            return Err(CalcError::for_input(
                ErrorCode::OutOfDomain,
                "target_discharge",
                "the target discharge cannot be bracketed within the numeric range of the calculation",
            ));
        }

        let mut depth = high;
        for _ in 0..1100 {
            let middle = low + (high - low) / 2.0;
            if middle <= low || middle >= high {
                depth = middle;
                break;
            }
            match manning_discharge(b, z, middle, n, slope) {
                Some(q) if q < target => low = middle,
                _ => high = middle,
            }
            depth = low + (high - low) / 2.0;
            if high - low <= 1e-12 * high {
                break;
            }
        }

        let section = channel_section(b, z, depth)?;
        let velocity = manning_velocity(section, n, slope).ok_or_else(|| {
            CalcError::for_input(
                ErrorCode::OutOfDomain,
                "target_discharge",
                "the solved flow is outside the numeric range of the calculation",
            )
        })?;
        let discharge = velocity * section.area;
        if !discharge.is_finite() || discharge <= 0.0 {
            return Err(CalcError::for_input(
                ErrorCode::OutOfDomain,
                "target_discharge",
                "the solved flow is outside the numeric range of the calculation",
            ));
        }

        ctx.step(
            "solve Manning's equation for y such that Q(y) = Q_target",
            depth,
            Some("m"),
        );
        ctx.step("A = (B + z·y)·y", section.area, Some("m^2"));
        ctx.step("P = B + 2·y·√(1 + z²)", section.perimeter, Some("m"));
        ctx.step("R = A / P", section.hydraulic_radius, Some("m"));
        ctx.step("V = (1/n)·R^(2/3)·S^(1/2)", velocity, Some("m/s"));
        ctx.step("Q = V·A", discharge, Some("m^3/s"));

        Ok(Outputs::new()
            .with("normal_depth", depth)
            .with("area", section.area)
            .with("wetted_perimeter", section.perimeter)
            .with("hydraulic_radius", section.hydraulic_radius)
            .with("velocity", velocity)
            .with("discharge", discharge))
    }
}

/// Head loss in one full, circular pipe using Darcy–Weisbach and a summed minor-loss coefficient.
#[derive(Debug, Default)]
pub struct DarcyWeisbachSinglePipe;

static SINGLE_PIPE_HEAD_LOSS: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
        id: "fluids.pipe.darcy_weisbach_head_loss".into(),
        version: 1,
        title: "Single-pipe head loss, Darcy–Weisbach".into(),
        summary: "Calculates velocity, Reynolds number, Darcy friction factor, velocity head, straight-pipe friction loss, fitting loss from a summed K coefficient, and total head loss for steady full flow in one circular pipe.".into(),
        inputs: vec![
            input("flow_rate", "Volumetric flow rate Q", Dimension::new(3, 0, -1, 0), Some("m^3/s"), Range::greater_than(0.0)),
            input("inside_diameter", "Inside pipe diameter D", LENGTH, Some("m"), Range::greater_than(0.0)),
            input("pipe_length", "Straight pipe length L", LENGTH, Some("m"), Range::greater_than(0.0)),
            input("absolute_roughness", "Absolute pipe wall roughness ε", LENGTH, Some("m"), Range::at_least(0.0)),
            input("kinematic_viscosity", "Fluid kinematic viscosity ν", Dimension::new(2, 0, -1, 0), Some("m^2/s"), Range::greater_than(0.0)),
            input("minor_loss_coefficient", "Sum of fitting and entrance/exit loss coefficients K, referenced to the pipe velocity head", Dimension::DIMENSIONLESS, None, Range::at_least(0.0)),
        ],
        outputs: vec![
            output("velocity", "Mean pipe velocity V", Dimension::new(1, 0, -1, 0), "m/s"),
            OutputSpec {
                name: "reynolds_number".into(),
                description: "Pipe Reynolds number Re = VD/ν".into(),
                dimension: Dimension::DIMENSIONLESS,
                ..Default::default()
            },
            OutputSpec {
                name: "friction_factor".into(),
                description: "Darcy friction factor f".into(),
                dimension: Dimension::DIMENSIONLESS,
                ..Default::default()
            },
            output("velocity_head", "Velocity head V²/(2g)", LENGTH, "m"),
            output("friction_head_loss", "Straight-pipe friction head loss h_f", LENGTH, "m"),
            output("minor_head_loss", "Fitting and local head loss h_m", LENGTH, "m"),
            output("total_head_loss", "Total single-pipe head loss h_L = h_f + h_m", LENGTH, "m"),
        ],
        references: vec![
            "USDA NRCS, National Engineering Handbook, Part 634, Chapter 4: Pipe Flow (210-634-4, 1st ed., Feb. 2022), Darcy–Weisbach §§634.0404–0405, Examples 4-7 and 4-10. Public domain. Example 4-7 is the worked head-loss reference case.".into(),
            "U.S. EPA, EPANET 2.2 Users Manual (2020), ch. 3 and ch. 13, Darcy–Weisbach friction-factor treatment by flow regime and minor-loss coefficient. Public domain.".into(),
        ],
        assumptions: vec![
            "Steady, incompressible, Newtonian flow that fills one circular pipe of constant inside diameter.".into(),
            "The Darcy friction factor uses f = 64/Re below Re = 2,000, the EPANET cubic Moody interpolation from Re = 2,000 to 4,000, and the Swamee–Jain approximation above Re = 4,000.".into(),
            "The supplied minor-loss coefficient K is the sum for all included fittings, entrance and exit losses, referenced to this pipe's velocity head. Enter K = 0 when there are no local losses to include.".into(),
            "Gravity is fixed at 9.80665 m/s². The result is head loss only; elevation change and pressure change are not included.".into(),
            super::NO_VALIDITY_RANGE.into(),
        ],
        validity: Vec::new(),
        examples: vec!["tests/reference/fluids.pipe.darcy_weisbach_head_loss/usda-neh-example-4-7.json".into()],
        ..Default::default()
    }
});

fn darcy_friction_factor(reynolds: f64, roughness: f64, diameter: f64) -> Option<f64> {
    let relative_roughness = roughness / diameter;
    let factor = if reynolds < 2_000.0 {
        64.0 / reynolds
    } else if reynolds <= 4_000.0 {
        // EPA EPANET's cubic interpolation from the Moody diagram, Dunlop (1991).
        let r = reynolds / 2_000.0;
        let y2 = relative_roughness / 3.7 + 5.74 / reynolds.powf(0.9);
        let y3 = -0.86859 * (relative_roughness / 3.7 + 5.74 / 4_000.0_f64.powf(0.9)).ln();
        let fa = 1.0 / y3.powi(2);
        let fb = fa * (2.0 - 0.00514215 / (y2 * y3));
        let x1 = 7.0 * fa - fb;
        let x2 = 0.128 - 17.0 * fa + 2.5 * fb;
        let x3 = -0.128 + 13.0 * fa - 2.0 * fb;
        let x4 = r * (0.032 - 3.0 * fa + 0.5 * fb);
        x1 + r * (x2 + r * (x3 + x4))
    } else {
        let argument = relative_roughness / 3.7 + 5.74 / reynolds.powf(0.9);
        0.25 / argument.log10().powi(2)
    };
    (factor.is_finite() && factor > 0.0).then_some(factor)
}

impl Calculation for DarcyWeisbachSinglePipe {
    fn descriptor(&self) -> &Descriptor {
        &SINGLE_PIPE_HEAD_LOSS
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let q = inputs.require("flow_rate")?;
        let diameter = inputs.require("inside_diameter")?;
        let length = inputs.require("pipe_length")?;
        let roughness = inputs.require("absolute_roughness")?;
        let viscosity = inputs.require("kinematic_viscosity")?;
        let minor_k = inputs.require("minor_loss_coefficient")?;

        if roughness >= diameter {
            return Err(CalcError::for_input(
                ErrorCode::OutOfDomain,
                "absolute_roughness",
                "absolute roughness must be smaller than the pipe inside diameter",
            ));
        }

        let area = std::f64::consts::PI * diameter * diameter / 4.0;
        let velocity = q / area;
        let reynolds = velocity * diameter / viscosity;
        if !area.is_finite()
            || area <= 0.0
            || !velocity.is_finite()
            || velocity <= 0.0
            || !reynolds.is_finite()
            || reynolds <= 0.0
        {
            return Err(CalcError::new(
                ErrorCode::OutOfDomain,
                "the pipe flow is outside the numeric range of the calculation",
            ));
        }

        let friction_factor =
            darcy_friction_factor(reynolds, roughness, diameter).ok_or_else(|| {
                CalcError::new(
                    ErrorCode::OutOfDomain,
                    "the Darcy friction factor is outside the numeric range of the calculation",
                )
            })?;
        let velocity_head = velocity * velocity / (2.0 * 9.80665);
        let friction_head_loss = friction_factor * (length / diameter) * velocity_head;
        let minor_head_loss = minor_k * velocity_head;
        let total_head_loss = friction_head_loss + minor_head_loss;
        if [
            velocity_head,
            friction_head_loss,
            minor_head_loss,
            total_head_loss,
        ]
        .into_iter()
        .any(|value| !value.is_finite() || value < 0.0)
        {
            return Err(CalcError::new(
                ErrorCode::OutOfDomain,
                "the pipe head loss is outside the numeric range of the calculation",
            ));
        }

        ctx.step("V = Q / (πD²/4)", velocity, Some("m/s"));
        ctx.step("Re = VD / ν", reynolds, None);
        let friction_equation = if reynolds < 2_000.0 {
            "f = 64 / Re (laminar)"
        } else if reynolds <= 4_000.0 {
            "f = cubic Moody interpolation (transitional)"
        } else {
            "f = 0.25 / [log10(ε/(3.7D) + 5.74/Re^0.9)]² (Swamee–Jain)"
        };
        ctx.step(friction_equation, friction_factor, None);
        ctx.step("V² / (2g)", velocity_head, Some("m"));
        ctx.step("h_f = f·(L/D)·V²/(2g)", friction_head_loss, Some("m"));
        ctx.step("h_m = K·V²/(2g)", minor_head_loss, Some("m"));
        ctx.step("h_L = h_f + h_m", total_head_loss, Some("m"));

        Ok(Outputs::new()
            .with("velocity", velocity)
            .with("reynolds_number", reynolds)
            .with("friction_factor", friction_factor)
            .with("velocity_head", velocity_head)
            .with("friction_head_loss", friction_head_loss)
            .with("minor_head_loss", minor_head_loss)
            .with("total_head_loss", total_head_loss))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InputValue, Registry, Request};

    fn call(inputs: &[(&str, f64, Option<&str>)]) -> Result<crate::Response, crate::ErrorEnvelope> {
        let mut r = Registry::new();
        r.register(Box::new(ManningTrapezoidal))
            .expect("valid descriptor");
        r.call(&Request {
            id: "fluids.open_channel.manning_trapezoidal".into(),
            version: Some(1),
            inputs: inputs
                .iter()
                .map(|(k, v, u)| {
                    let value = InputValue {
                        unit: u.map(str::to_owned),
                        ..InputValue::number(*v)
                    };
                    ((*k).to_owned(), value)
                })
                .collect(),
            output_units: Default::default(),
        })
    }

    fn channel(b: f64, z: f64, y: f64) -> Vec<(&'static str, f64, Option<&'static str>)> {
        vec![
            ("bottom_width", b, Some("m")),
            ("side_slope", z, None),
            ("depth", y, Some("m")),
            ("manning_n", 0.013, None),
            ("bed_slope", 0.002, None),
        ]
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-12 * b.abs(), "{a} vs {b}");
    }

    /// A scalar output's value (this calculation has no list outputs).
    fn out(r: &crate::Response, name: &str) -> f64 {
        r.outputs[name].value.as_scalar().expect("scalar output")
    }

    #[test]
    fn rectangle_and_triangle_are_special_cases() {
        // Rectangle 2 m x 1 m: A = 2, P = 4, R = 0.5.
        let r = call(&channel(2.0, 0.0, 1.0)).expect("rectangle");
        close(out(&r, "area"), 2.0);
        close(out(&r, "wetted_perimeter"), 4.0);
        close(out(&r, "hydraulic_radius"), 0.5);
        // Triangle, z = 1, y = 1: A = 1, P = 2·√2.
        let r = call(&channel(0.0, 1.0, 1.0)).expect("triangle");
        close(out(&r, "area"), 1.0);
        close(out(&r, "wetted_perimeter"), 2.0 * 2.0_f64.sqrt());
        // V and Q follow from R by the SI formula.
        let v = 0.5_f64.powf(2.0 / 3.0) * 0.002_f64.sqrt() / 0.013;
        let r = call(&channel(2.0, 0.0, 1.0)).expect("rectangle");
        close(out(&r, "velocity"), v);
        close(out(&r, "discharge"), 2.0 * v);
        assert_eq!(r.trace.len(), 5);
    }

    #[test]
    fn area_and_perimeter_follow_the_geometry_when_the_depth_is_not_one() {
        // The special-case test above uses y = 1, where (B + z·y)·y and (B + z)·y coincide. Here B = 2 m, z = 2, y = 0.5 m.
        // Independent geometry: top width T = B + 2zy; A = (B + T)/2 · y; each side slopes over √(y² + (zy)²).
        let (b, z, y): (f64, f64, f64) = (2.0, 2.0, 0.5);
        let top_width = b + 2.0 * z * y;
        let area = (b + top_width) / 2.0 * y;
        let perimeter = b + 2.0 * (y * y + (z * y).powi(2)).sqrt();
        let r = call(&channel(b, z, y)).expect("trapezoid");
        close(out(&r, "area"), area);
        close(out(&r, "wetted_perimeter"), perimeter);
        close(out(&r, "hydraulic_radius"), area / perimeter);
        let v = (area / perimeter).powf(2.0 / 3.0) * 0.002_f64.sqrt() / 0.013;
        close(out(&r, "velocity"), v);
        close(out(&r, "discharge"), v * area);
    }

    #[test]
    fn every_trace_step_has_the_right_unit_and_is_an_output() {
        // A, P, R, V, Q: the registry accepts any valid internal unit, so the unit of each step is asserted here.
        let r = call(&channel(2.0, 0.0, 1.0)).expect("rectangle");
        let units: Vec<_> = r.trace.iter().map(|s| s.unit.as_deref()).collect();
        assert_eq!(
            units,
            [
                Some("m^2"),
                Some("m"),
                Some("m"),
                Some("m/s"),
                Some("m^3/s")
            ]
        );
        let names = [
            "area",
            "wetted_perimeter",
            "hydraulic_radius",
            "velocity",
            "discharge",
        ];
        for (step, name) in r.trace.iter().zip(names) {
            close(step.value.expect("numeric step"), out(&r, name));
        }
    }

    #[test]
    fn no_channel_is_out_of_domain() {
        let e = call(&channel(0.0, 0.0, 1.0)).expect_err("no channel");
        assert_eq!(e.0[0].code, ErrorCode::OutOfDomain);
        assert_eq!(e.0[0].input.as_deref(), Some("bottom_width"));
    }

    #[test]
    fn extreme_channel_inputs_return_domain_errors() {
        for inputs in [channel(1e308, 1.0, 2.0), channel(0.0, 1.0, 1e-200)] {
            let err = call(&inputs).expect_err("channel area outside finite range");
            assert_eq!(err.0[0].code, ErrorCode::OutOfDomain);
        }
        let mut inputs = channel(2.0, 1.0, 2.0);
        inputs[3].1 = f64::from_bits(1);
        let err = call(&inputs).expect_err("velocity outside finite range");
        assert_eq!(err.0[0].code, ErrorCode::OutOfDomain);
    }

    #[test]
    fn steep_side_with_finite_geometry_is_measured() {
        let result = call(&channel(0.0, 1e200, 1e-100)).expect("finite channel");
        close(out(&result, "area"), 1.0);
        close(out(&result, "wetted_perimeter"), 2e100);
    }

    #[test]
    fn invalid_inputs_are_reported_together() {
        let mut inputs = channel(-1.0, 2.0, 0.0);
        inputs[3].1 = 0.0; // n
        let e = call(&inputs).expect_err("invalid");
        let names: Vec<_> = e.0.iter().map(|x| (x.code, x.input.clone())).collect();
        assert_eq!(
            names,
            vec![
                (ErrorCode::OutOfDomain, Some("bottom_width".into())),
                (ErrorCode::OutOfDomain, Some("depth".into())),
                (ErrorCode::OutOfDomain, Some("manning_n".into())),
            ]
        );
    }

    #[test]
    fn units_of_the_inputs_do_not_change_the_result() {
        // HDS-4 Example 4.2 entered in feet, slope as a percentage.
        let f = 0.3048;
        let feet = call(&[
            ("bottom_width", 1.5 / f, Some("ft")),
            ("side_slope", 2.0, None),
            ("depth", 0.6 / f, Some("ft")),
            ("manning_n", 0.013, None),
            ("bed_slope", 0.2, Some("%")),
        ])
        .expect("feet");
        let metres = call(&[
            ("bottom_width", 1.5, Some("m")),
            ("side_slope", 2.0, None),
            ("depth", 0.6, Some("m")),
            ("manning_n", 0.013, None),
            ("bed_slope", 0.002, None),
        ])
        .expect("metres");
        for name in ["area", "wetted_perimeter", "velocity", "discharge"] {
            close(out(&feet, name), out(&metres, name));
        }
    }

    #[test]
    fn a_depth_without_a_unit_is_refused() {
        let mut inputs = channel(2.0, 0.0, 1.0);
        inputs[2].2 = None;
        let e = call(&inputs).expect_err("bare number");
        assert_eq!(e.0[0].code, ErrorCode::MissingUnit);
    }
}
