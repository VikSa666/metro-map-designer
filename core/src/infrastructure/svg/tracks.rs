use std::collections::HashSet;

use crate::{
    domain::{LineId, Track},
    errors::CustomError,
    infrastructure::svg::{bezier, escape_xml, primitives::SvgPath, SvgViewport},
    MetroMap, SvgOptions, SvgPoint,
};

pub(super) const TRACK_STROKE_WIDTH: f32 = 6.;
const TRACK_LANE_SPACING: f32 = TRACK_STROKE_WIDTH * 1.1;
const DEFAULT_CORNER_RADIUS: f32 = 64.;

impl MetroMap {
    pub(super) fn draw_track(
        &self,
        track: &Track,
        viewport: &SvgViewport,
        line_ids: &HashSet<&LineId>,
        options: &SvgOptions,
    ) -> Result<Vec<SvgPath>, CustomError> {
        let mut paths = Vec::new();
        let mut points = Vec::new();
        let node_from = self.node_by_id(track.origin())?;
        let node_to = self.node_by_id(track.destination())?;

        points.push(viewport.transform(node_from.x() as f32, node_from.y() as f32));

        for point in track.geometry() {
            points.push(viewport.transform(*point.x() as f32, *point.y() as f32));
        }

        points.push(viewport.transform(node_to.x() as f32, node_to.y() as f32));

        let mut line_ids = line_ids.iter().collect::<Vec<_>>();
        line_ids.sort_by_key(|line_id| line_id.to_string());

        for (index, line_id) in line_ids.iter().enumerate() {
            let line = self
                .get_line(line_id)
                .ok_or_else(|| CustomError::LineIdNotFound {
                    id: line_id.to_string(),
                })?;
            let offset = (index as f32 - (line_ids.len() - 1) as f32 / 2.) * TRACK_LANE_SPACING;
            let lane_points = offset_polyline(&points, offset);
            let lane_points = lane_points
                .into_iter()
                .map(|(x, y)| SvgPoint::from((x, y)))
                .collect::<Vec<_>>();
            let commands = bezier::rounded_polyline(
                &lane_points,
                options.corner_radius.unwrap_or(DEFAULT_CORNER_RADIUS),
            );
            let path = SvgPath::new(
                "none".to_string(),
                escape_xml(&line.color().to_string()),
                TRACK_STROKE_WIDTH as f64,
                "round".to_string(),
                "round".to_string(),
                None,
            )
            .with_commands(commands);

            paths.push(path)
        }

        Ok(paths)
    }

    pub(super) fn draw_tracks(
        &self,
        viewport: &SvgViewport,
        options: &SvgOptions,
    ) -> Result<Vec<SvgPath>, CustomError> {
        let mut tracks = Vec::new();
        let track_line_index = self.build_track_line_index();
        for track in self.tracks() {
            let lines = track_line_index.get(track.id());
            if let Some(lines) = lines {
                let mut track = self.draw_track(&track, viewport, lines, options)?;
                tracks.append(&mut track);
            }
        }
        Ok(tracks)
    }
}

/// Returns a polyline shifted by a signed distance along its segment normals.
///
/// Positive offsets move points to the left of the direction of travel. At
/// vertices, neighboring normals are combined with a bounded miter to keep the
/// offset continuous. If the offset is zero or fewer than two points are given,
/// the input points are returned unchanged; degenerate vertices without a usable
/// normal are also left in place.
fn offset_polyline(points: &[(f32, f32)], offset: f32) -> Vec<(f32, f32)> {
    if offset == 0. || points.len() < 2 {
        return points.to_vec();
    }

    let normals = points
        .windows(2)
        .map(|pair| {
            let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
            let length = dx.hypot(dy);
            if length == 0. {
                None
            } else {
                Some((-dy / length, dx / length))
            }
        })
        .collect::<Vec<_>>();

    points
        .iter()
        .enumerate()
        .map(|(index, &(x, y))| {
            let previous = normals[..index].iter().rev().find_map(|normal| *normal);
            let next = normals[index..].iter().find_map(|normal| *normal);

            let Some(normal) = miter_normal(previous, next) else {
                return (x, y);
            };
            (x + normal.0 * offset, y + normal.1 * offset)
        })
        .collect()
}

/// Computes the offset direction at a polyline vertex from its neighboring normals.
///
/// At a corner, the normalized sum of the normals is scaled to keep the offset
/// aligned with both segments. The scale is limited to avoid excessively long
/// miters; at endpoints or degenerate corners, a single available normal is used.
/// Returns `None` when neither neighboring segment has a usable normal.
fn miter_normal(previous: Option<(f32, f32)>, next: Option<(f32, f32)>) -> Option<(f32, f32)> {
    match (previous, next) {
        (Some(previous), Some(next)) => {
            let (x, y) = (previous.0 + next.0, previous.1 + next.1);
            let length = x.hypot(y);
            if length == 0. {
                Some(next)
            } else {
                let miter = (x / length, y / length);
                let projection = miter.0 * next.0 + miter.1 * next.1;
                if projection.abs() < f32::EPSILON {
                    Some(next)
                } else {
                    let scale = (1. / projection).clamp(-4., 4.);
                    Some((miter.0 * scale, miter.1 * scale))
                }
            }
        }
        (Some(normal), None) | (None, Some(normal)) => Some(normal),
        (None, None) => None,
    }
}
