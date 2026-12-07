// Provenance: OpenAI Codex, GPT-6 Luna (gpt-6-luna), 2026-12-07.

//! Roadway geometry calculations.

use crate::{
    CalcError, Calculation, Context, Descriptor, ErrorCode, Group, InputKind, InputSpec, Inputs,
    ListLength, OutputKind, OutputSpec, Outputs, Range,
};
use civkit_units::Dimension;
use std::sync::LazyLock;

const STATIONS: &str = "stations";
const STATION: &str = "station";

fn length_input(name: &str, description: &str, domain: Range) -> InputSpec {
    InputSpec {
        name: name.into(),
        description: description.into(),
        dimension: Dimension::LENGTH,
        si_unit: Some("m".into()),
        display_unit: Some("m".into()),
        required: true,
        domain,
        ..Default::default()
    }
}

fn profile_input(name: &str, description: &str, domain: Range) -> InputSpec {
    InputSpec {
        name: name.into(),
        description: description.into(),
        dimension: Dimension::DIMENSIONLESS,
        required: true,
        domain,
        ..Default::default()
    }
}

fn profile_output(name: &str, description: &str) -> OutputSpec {
    OutputSpec {
        name: name.into(),
        description: description.into(),
        dimension: Dimension::LENGTH,
        si_unit: Some("m".into()),
        display_unit: Some("m".into()),
        ..Default::default()
    }
}

fn station_output(
    name: &str,
    description: &str,
    dimension: Dimension,
    unit: Option<&str>,
) -> OutputSpec {
    OutputSpec {
        name: name.into(),
        description: description.into(),
        dimension,
        si_unit: unit.map(Into::into),
        display_unit: unit.map(Into::into),
        kind: OutputKind::List,
        length: Some(ListLength {
            group: STATIONS.into(),
            offset: 0,
            item: STATION.into(),
        }),
    }
}

/// Elevation and grade along a symmetric parabolic vertical curve.
#[derive(Debug, Default)]
pub struct ParabolicVerticalCurve;

static DESCRIPTOR: LazyLock<Descriptor> = LazyLock::new(|| {
    Descriptor {
    id: "transportation.roadway.parabolic_vertical_curve".into(),
    version: 1,
    title: "Parabolic roadway vertical curve".into(),
    summary: "For a symmetric parabolic vertical curve, calculates the elevation and grade at each requested station from the VPC station and elevation, curve length, and incoming and outgoing tangent grades. Uses E(s) = E_VPC + g₁·s + (g₂ − g₁)·s²/(2L) and g(s) = g₁ + (g₂ − g₁)·s/L, where s is distance from the VPC.".into(),
    inputs: vec![
        length_input("vpc_station", "Station of the vertical point of curvature (VPC)", Range::UNBOUNDED),
        length_input("vpc_elevation", "Elevation at the VPC", Range::UNBOUNDED),
        length_input("curve_length", "Length L from the VPC to the VPT", Range::greater_than(0.0)),
        profile_input("grade_in", "Incoming tangent grade g₁ as a decimal (0.0175 = 1.75%)", Range::UNBOUNDED),
        profile_input("grade_out", "Outgoing tangent grade g₂ as a decimal (-0.01 = -1%)", Range::UNBOUNDED),
        InputSpec {
            name: "stations".into(),
            description: "Requested profile stations, strictly increasing and within the VPC–VPT interval".into(),
            dimension: Dimension::LENGTH,
            si_unit: Some("m".into()),
            display_unit: Some("m".into()),
            required: true,
            kind: InputKind::List,
            group: Some(STATIONS.into()),
            ..Default::default()
        },
    ],
    groups: vec![Group {
        name: STATIONS.into(),
        item: STATION.into(),
        min_len: 1,
        description: "Stations along the curve in increasing order. Each output list follows this same order.".into(),
    }],
    outputs: vec![
        profile_output("vpt_station", "Station of the vertical point of tangency (VPT)"),
        profile_output("vpt_elevation", "Elevation at the VPT"),
        profile_output("high_point_station", "Station of the curve's highest point, including an endpoint if the curve has no interior crest"),
        profile_output("high_point_elevation", "Elevation of the curve's highest point"),
        profile_output("low_point_station", "Station of the curve's lowest point, including an endpoint if the curve has no interior sag"),
        profile_output("low_point_elevation", "Elevation of the curve's lowest point"),
        station_output("elevations", "Profile elevation at each requested station", Dimension::LENGTH, Some("m")),
        station_output("grades", "Profile grade at each requested station as a decimal", Dimension::DIMENSIONLESS, None),
    ],
    references: vec![
        "FHWA, Bridge Geometry Manual, HIF-22034 (2022), §3.3, Examples 3.3–3.4 and Table 3.2: symmetric parabolic vertical curve elevations, grades and high point. Public domain (US federal government work).".into(),
    ],
    assumptions: vec![
        "The curve is a symmetric parabola with constant rate of change of grade and equal horizontal distance from VPI to VPC and VPT.".into(),
        "Grades are decimal rise-over-run values, not percentages; stations and elevations use the same length unit after conversion to SI.".into(),
        "Requested stations must be within the closed VPC–VPT interval and strictly increase. Highest and lowest points are selected from the endpoints and, when the tangent grades change sign, the interior zero-grade point.".into(),
        super::NO_VALIDITY_RANGE.into(),
    ],
    examples: vec!["tests/reference/transportation.roadway.parabolic_vertical_curve/fhwa-hif-22034-ex3-3.json".into()],
    ..Default::default()
}
});

impl Calculation for ParabolicVerticalCurve {
    fn descriptor(&self) -> &Descriptor {
        &DESCRIPTOR
    }

    fn compute(&self, inputs: &Inputs, ctx: &mut Context) -> Result<Outputs, CalcError> {
        let vpc_station = inputs.require("vpc_station")?;
        let vpc_elevation = inputs.require("vpc_elevation")?;
        let length = inputs.require("curve_length")?;
        let grade_in = inputs.require("grade_in")?;
        let grade_out = inputs.require("grade_out")?;
        let stations = inputs.list("stations")?;
        let vpt_station = vpc_station + length;
        let vpt_elevation = vpc_elevation + length * (grade_in / 2.0 + grade_out / 2.0);
        if !vpt_station.is_finite() || !vpt_elevation.is_finite() {
            return Err(CalcError::for_input(
                ErrorCode::OutOfDomain,
                "curve_length",
                "the vertical curve endpoint is outside the numeric range of the calculation",
            ));
        }

        let vpc = (vpc_station, vpc_elevation);
        let vpt = (vpt_station, vpt_elevation);
        let mut high_point = if vpt.1 > vpc.1 { vpt } else { vpc };
        let mut low_point = if vpt.1 < vpc.1 { vpt } else { vpc };
        let opposite_grades =
            (grade_in < 0.0 && grade_out > 0.0) || (grade_in > 0.0 && grade_out < 0.0);
        if opposite_grades {
            let grade_change = grade_out - grade_in;
            let offset = (-grade_in / grade_change) * length;
            let station = vpc_station + offset;
            let elevation =
                vpc_elevation + grade_in * offset + grade_change * offset / length * offset / 2.0;
            if !station.is_finite() || !elevation.is_finite() {
                return Err(CalcError::for_input(
                    ErrorCode::OutOfDomain,
                    "curve_length",
                    "the curve's zero-grade point is outside the numeric range of the calculation",
                ));
            }
            let candidate = (station, elevation);
            if elevation > high_point.1 {
                high_point = candidate;
            }
            if elevation < low_point.1 {
                low_point = candidate;
            }
        }

        let mut elevations = Vec::with_capacity(stations.len());
        let mut grades = Vec::with_capacity(stations.len());
        for k in 0..stations.len() {
            let station = stations[k];
            if station < vpc_station || station > vpt_station {
                let mut error = CalcError::for_input(
                    ErrorCode::OutOfDomain,
                    "stations",
                    format!("station {} must lie between the VPC and VPT", k + 1),
                );
                error.index = Some(k);
                return Err(error);
            }
            if k > 0 && station <= stations[k - 1] {
                let mut error = CalcError::for_input(
                    ErrorCode::OutOfDomain,
                    "stations",
                    format!(
                        "station {} must be greater than the previous station",
                        k + 1
                    ),
                );
                error.index = Some(k);
                return Err(error);
            }

            let offset = station - vpc_station;
            let grade_change = grade_out - grade_in;
            let elevation =
                vpc_elevation + grade_in * offset + grade_change * offset / length * offset / 2.0;
            let grade = grade_in + grade_change * (offset / length);
            if !elevation.is_finite() || !grade.is_finite() {
                let mut error = CalcError::for_input(
                    ErrorCode::OutOfDomain,
                    "stations",
                    format!(
                        "profile at station {} is outside the numeric range of the calculation",
                        k + 1
                    ),
                );
                error.index = Some(k);
                return Err(error);
            }
            ctx.step_item(
                STATION,
                k,
                "E(s) = E_VPC + g₁·s + (g₂ − g₁)·s²/(2L)",
                elevation,
                Some("m"),
            );
            ctx.step_item(STATION, k, "g(s) = g₁ + (g₂ − g₁)·s/L", grade, None);
            elevations.push(elevation);
            grades.push(grade);
        }
        ctx.step("station VPT = station VPC + L", vpt_station, Some("m"));
        ctx.step(
            "elevation VPT = elevation VPC + L·(g₁ + g₂)/2",
            vpt_elevation,
            Some("m"),
        );
        ctx.step("station of highest curve point", high_point.0, Some("m"));
        ctx.step("elevation of highest curve point", high_point.1, Some("m"));
        ctx.step("station of lowest curve point", low_point.0, Some("m"));
        ctx.step("elevation of lowest curve point", low_point.1, Some("m"));

        Ok(Outputs::new()
            .with("vpt_station", vpt_station)
            .with("vpt_elevation", vpt_elevation)
            .with("high_point_station", high_point.0)
            .with("high_point_elevation", high_point.1)
            .with("low_point_station", low_point.0)
            .with("low_point_elevation", low_point.1)
            .with_list("elevations", elevations)
            .with_list("grades", grades))
    }
}
