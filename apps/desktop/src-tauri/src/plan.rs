use std::collections::BTreeMap;
use std::f64::consts::TAU;

use civkit_drawing::{
    Boundary, Budget, Drawing, Edge, EntityKind, Event, ExpandLimits, NameId, Placed, Vertex,
    expand,
};
use civkit_geometry::{Affine2, Point};
use serde::{Deserialize, Serialize};

const MAX_POINTS: usize = 60_000;
const MAX_STROKES: usize = 12_000;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Plan {
    pub(crate) layers: Vec<PlanLayer>,
    pub(crate) partial: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct PlanLayer {
    pub(crate) name: String,
    pub(crate) paths: Vec<Vec<[f64; 2]>>,
}

#[derive(Default)]
struct Collector {
    paths: BTreeMap<NameId, Vec<Vec<[f64; 2]>>>,
    points: usize,
    strokes: usize,
    partial: bool,
}

pub(crate) fn preview(drawing: &Drawing) -> Plan {
    let budget = Budget::new(16 * 1024 * 1024);
    let mut collector = Collector::default();
    let expanded = expand(
        drawing,
        &budget,
        &ExpandLimits {
            max_work: 100_000,
            ..ExpandLimits::default()
        },
        |event| match event {
            Event::Placed(placed) if !collector.full() => collector.visit(placed),
            Event::Placed(_) | Event::Skipped(_) => collector.partial = true,
            _ => {}
        },
    );
    Plan {
        layers: collector
            .paths
            .into_iter()
            .map(|(id, paths)| PlanLayer {
                name: drawing.name(id).to_owned(),
                paths,
            })
            .collect(),
        partial: collector.partial || expanded.is_err(),
    }
}

impl Collector {
    fn full(&self) -> bool {
        self.points >= MAX_POINTS - 1 || self.strokes >= MAX_STROKES
    }

    fn path(
        &mut self,
        layer: NameId,
        transform: &Affine2,
        points: impl IntoIterator<Item = Point>,
    ) {
        if self.full() {
            self.partial = true;
            return;
        }
        let mut path = Vec::new();
        for point in points {
            if self.points + path.len() == MAX_POINTS {
                self.partial = true;
                break;
            }
            let Ok(point) = transform.apply(point) else {
                self.partial = true;
                return;
            };
            path.push([point.x, point.y]);
        }
        if path.len() >= 2 {
            self.points += path.len();
            self.strokes += 1;
            self.paths.entry(layer).or_default().push(path);
        }
    }

    fn visit(&mut self, placed: Placed<'_>) {
        let Some(transform) = placed.plan_transform() else {
            self.partial = true;
            return;
        };
        let layer = placed.layer;
        match &placed.entity.kind {
            EntityKind::Line { start, end } => {
                self.path(
                    layer,
                    &transform,
                    [Point::new(start.x, start.y), Point::new(end.x, end.y)],
                );
            }
            EntityKind::Circle { center, radius } => {
                self.path(
                    layer,
                    &transform,
                    arc(Point::new(center.x, center.y), *radius, 0.0, TAU),
                );
            }
            EntityKind::Arc {
                center,
                radius,
                start_deg,
                end_deg,
            } => {
                self.path(
                    layer,
                    &transform,
                    edge_arc(
                        Point::new(center.x, center.y),
                        *radius,
                        *start_deg,
                        *end_deg,
                        true,
                    ),
                );
            }
            EntityKind::Polyline(p) => {
                self.path(layer, &transform, polyline(&p.vertices, p.closed))
            }
            EntityKind::Hatch(hatch) => {
                for path in hatch.paths.iter() {
                    if self.full() {
                        self.partial = true;
                        break;
                    }
                    match &path.boundary {
                        Boundary::Polyline { vertices, closed } => {
                            self.path(layer, &transform, polyline(vertices, *closed));
                        }
                        Boundary::Edges(edges) => {
                            for edge in edges.iter() {
                                if self.full() {
                                    self.partial = true;
                                    break;
                                }
                                match *edge {
                                    Edge::Line { start, end } => {
                                        self.path(
                                            layer,
                                            &transform,
                                            [
                                                Point::new(start.x, start.y),
                                                Point::new(end.x, end.y),
                                            ],
                                        );
                                    }
                                    Edge::Arc {
                                        center,
                                        radius,
                                        start_deg,
                                        end_deg,
                                        counter_clockwise,
                                    } => {
                                        self.path(
                                            layer,
                                            &transform,
                                            edge_arc(
                                                Point::new(center.x, center.y),
                                                radius,
                                                start_deg,
                                                end_deg,
                                                counter_clockwise,
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                        Boundary::NotSupported { .. } => self.partial = true,
                    }
                }
            }
            _ => {}
        }
    }
}

fn arc(center: Point, radius: f64, start: f64, sweep: f64) -> impl Iterator<Item = Point> {
    let count = ((sweep.abs() / TAU * 72.0).ceil() as u32).clamp(1, 72);
    (0..=count).map(move |index| {
        let angle = start + sweep * f64::from(index) / f64::from(count);
        let (sin, cos) = angle.sin_cos();
        Point::new(center.x + radius * cos, center.y + radius * sin)
    })
}

fn edge_arc(
    center: Point,
    radius: f64,
    start: f64,
    end: f64,
    ccw: bool,
) -> impl Iterator<Item = Point> {
    let delta = (end.rem_euclid(360.0) - start.rem_euclid(360.0)).rem_euclid(360.0);
    let sweep = if delta == 0.0 && end != start {
        360.0
    } else {
        delta
    };
    // Clockwise hatch edges use complementary angles, as in the drawing engine.
    let sign = if ccw { 1.0 } else { -1.0 };
    arc(
        center,
        radius,
        sign * start.rem_euclid(360.0).to_radians(),
        sign * sweep.to_radians(),
    )
}

fn polyline(vertices: &[Vertex], closed: bool) -> impl Iterator<Item = Point> + '_ {
    let length = vertices.len();
    let segments = if closed && length > 1 {
        length
    } else {
        length.saturating_sub(1)
    };
    let start = vertices.first().map(|v| Point::new(v.x, v.y));
    start
        .into_iter()
        .chain((0..segments).flat_map(move |index| {
            let a = vertices[index];
            let b = vertices[(index + 1) % length];
            let end = Point::new(b.x, b.y);
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            // Chord midpoint plus its perpendicular bisector offset. Tessellation is for viewing only.
            let offset = (1.0 / a.bulge - a.bulge) / 4.0;
            let center = Point::new(a.x + dx / 2.0 - dy * offset, a.y + dy / 2.0 + dx * offset);
            let radius = (a.x - center.x).hypot(a.y - center.y);
            let start = (a.y - center.y).atan2(a.x - center.x);
            let interior = (a.bulge != 0.0 && radius.is_finite() && radius > 0.0)
                .then(|| arc(center, radius, start, 4.0 * a.bulge.atan()).skip(1));
            let mut interior = interior.into_iter().flatten().peekable();
            std::iter::from_fn(move || {
                let p = interior.next()?;
                if interior.peek().is_some() {
                    Some(p)
                } else {
                    None
                }
            })
            .chain(std::iter::once(end))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use civkit_drawing::{AnalysisOptions, analyze_dxf};

    #[test]
    fn imported_plans_include_curves_and_expanded_block_layers()
    -> Result<(), Box<dyn std::error::Error>> {
        let metres = include_bytes!("../../../../tests/fixtures/dxf/f1_site_plan_m.dxf");
        let millimetres = include_bytes!("../../../../tests/fixtures/dxf/f2_site_plan_mm.dxf");
        let blocks = include_bytes!("../../../../tests/fixtures/dxf/f5_blocks_inserts.dxf");
        for file in [metres.as_slice(), millimetres.as_slice()] {
            let analysis = analyze_dxf(file, &AnalysisOptions::default())?;
            let plan = preview(analysis.drawing());
            let drain = plan
                .layers
                .iter()
                .find(|layer| layer.name == "DRAIN")
                .expect("drain layer");
            assert!(drain.paths.iter().any(|path| path.len() > 10));
            assert!(plan.layers.iter().any(|layer| layer.name == "HATCH"));
        }
        let analysis = analyze_dxf(blocks, &AnalysisOptions::default())?;
        let plan = preview(analysis.drawing());
        let parking = plan
            .layers
            .iter()
            .find(|layer| layer.name == "PARKING")
            .expect("expanded block layer");
        assert_eq!(parking.paths.len(), 26);
        assert!(plan.layers.iter().any(|layer| layer.name == "LANDSCAPE"));
        assert!(!plan.partial);
        Ok(())
    }
}
