use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use wasm_bindgen::prelude::wasm_bindgen;

pub(crate) mod bezier;
pub(crate) mod nodes;
pub(crate) mod primitives;
pub(crate) mod tracks;

use self::primitives::PathCommand;
use crate::infrastructure::svg::primitives::SvgPath;
use crate::{
    domain::{LineId, TrackId},
    errors::CustomError,
    MetroMap,
};

pub const DEFAULT_WIDTH: f32 = 2400.;
pub const DEFAULT_PADDING: f32 = 20.;

#[wasm_bindgen]
#[derive(Default)]
pub struct SvgOptions {
    pub width: Option<f32>,
    pub padding: Option<f32>,
    /// Curvature radius of the corners used to compute Bézier curve in SVG (using `Q` command).
    ///
    /// # Default
    /// Defaults to 64
    pub corner_radius: Option<f32>,
    // TODO: More needed in the future
}

#[wasm_bindgen]
#[allow(unused)]
pub struct SvgMetroMap {
    svg: String,
    width: f32,
    height: f32,
}

#[wasm_bindgen]
impl SvgMetroMap {
    pub fn svg(&self) -> String {
        self.svg.to_string()
    }
}

struct SvgViewport {
    width: f32,
    height: f32,
    scale: f32,
    offset_x: f32,
    offset_y: f32,
    min_x: f32,
    min_y: f32,
}

impl SvgViewport {
    fn transform(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.offset_x + (x - self.min_x) * self.scale,
            self.offset_y + (y - self.min_y) * self.scale,
        )
    }
}

/// Replace special characters by HTML entities.
fn escape_xml(value: &str) -> String {
    value
        .replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("\'", "&apos;")
}

impl MetroMap {
    pub fn to_svg(&self, options: &SvgOptions) -> Result<SvgMetroMap, CustomError> {
        let width = options.width.unwrap_or(DEFAULT_WIDTH);
        let padding = options.padding.unwrap_or(DEFAULT_PADDING);
        // Early return if no nodes in map
        if self.nodes().is_empty() {
            return Ok(SvgMetroMap {
                svg: format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} 0" />"#
                ),
                width,
                height: 0.,
            });
        }

        let xs = self.nodes().iter().map(|node| node.x() as f32).chain(
            self.tracks()
                .iter()
                .flat_map(|track| track.geometry().iter().map(|point| *point.x() as f32)),
        );
        let ys = self.nodes().iter().map(|node| node.y() as f32).chain(
            self.tracks()
                .iter()
                .flat_map(|track| track.geometry().iter().map(|point| *point.y() as f32)),
        );

        let Some(min_x) = xs.clone().min_by(f32::total_cmp) else {
            return Err(CustomError::SvgExportError(
                "could not calculate the minimum of x coordinates".to_string(),
            ));
        };
        let Some(max_x) = xs.max_by(f32::total_cmp) else {
            return Err(CustomError::SvgExportError(
                "could not calculate the maximum of x coordinates".to_string(),
            ));
        };
        let Some(min_y) = ys.clone().min_by(f32::total_cmp) else {
            return Err(CustomError::SvgExportError(
                "could not calculate the minimum of y coordinates".to_string(),
            ));
        };
        let Some(max_y) = ys.max_by(f32::total_cmp) else {
            return Err(CustomError::SvgExportError(
                "could not calculate the maximum of y coordinates".to_string(),
            ));
        };

        if max_x - min_x <= 0. {
            return Err(CustomError::SvgExportError(format!(
                "Coordinates X have max {max_x} and min {min_x}"
            )));
        }

        if max_y - min_y <= 0. {
            return Err(CustomError::SvgExportError(format!(
                "Coordinates Y have max {max_y} and min {min_y}"
            )));
        }

        let (range_x, range_y) = (max_x - min_x, max_y - min_y);
        let height = width * (range_y / range_x);

        let scale = f32::min(
            (width - 2. * padding) / range_x,
            (height - 2. * padding) / range_y,
        );

        let offset_x = (width - range_x * scale) / 2.;
        let offset_y = (height - range_y * scale) / 2.;

        let viewport = SvgViewport {
            width,
            height,
            scale,
            offset_x,
            offset_y,
            min_x,
            min_y,
        };

        let mut svg = String::new();

        writeln!(
            svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">"#,
            viewport.width, viewport.height
        )?;

        let track_primitives = self.draw_tracks(&viewport, options)?;
        for path in track_primitives {
            writeln!(svg, "{path}")?;
        }
        let node_primitives = self.draw_nodes(&viewport)?;
        for circle in node_primitives {
            writeln!(svg, "{circle}")?;
        }

        writeln!(svg, "</svg>")?;
        Ok(SvgMetroMap { svg, width, height })
    }

    /// Builds an index to know which line uses each track
    ///
    /// ```txt
    /// TrackId -> [LineId, LineId, ...]
    /// ```
    fn build_track_line_index(&self) -> HashMap<TrackId, HashSet<&LineId>> {
        let mut index: HashMap<TrackId, HashSet<&LineId>> = HashMap::new();

        for line in self.lines() {
            for route in line.routes() {
                for track_id in route.tracks() {
                    index
                        .entry(track_id.clone())
                        .or_insert_with(HashSet::new)
                        .insert(line.id());
                }
            }
        }
        index
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::{
        domain::{Line, NetworkNode, Node, Route, Track},
        infrastructure::svg::tracks::TRACK_STROKE_WIDTH,
    };

    use super::*;

    #[test]
    fn shared_track_is_drawn_as_separate_colored_parallel_paths() {
        let origin = NetworkNode::new(Node::Edge, (0., 0.).into());
        let destination = NetworkNode::new(Node::Edge, (100., 100.).into());
        let track_id = TrackId::from("track-1");
        let route = || {
            Route::new(
                "route-1".to_string(),
                None,
                BTreeSet::from([track_id.clone()]),
            )
        };
        let metro_map = MetroMap::new(
            "map",
            vec![origin.clone(), destination.clone()],
            vec![
                Line::new("line-a", "A", "#ff0000", vec![route()]),
                Line::new("line-b", "B", "#0000ff", vec![route()]),
            ],
            vec![Track::new(
                "track-1",
                origin.id().clone(),
                destination.id().clone(),
                vec![],
            )],
        );

        let svg = metro_map
            .to_svg(&SvgOptions {
                width: Some(200.),
                padding: Some(20.),
                ..Default::default()
            })
            .unwrap_or_else(|error| panic!("{error}"))
            .svg;

        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("stroke=\"#ff0000\""));
        assert!(svg.contains("stroke=\"#0000ff\""));
        assert_eq!(svg.matches("<path ").count(), 2);

        let path_data = svg
            .lines()
            .filter_map(|line| line.split_once(r#" d=""#).map(|(_, rest)| rest))
            .map(|rest| rest.split('"').next().unwrap())
            .collect::<Vec<_>>();
        assert_ne!(path_data[0], path_data[1]);
    }

    #[test]
    fn geometry_outside_station_bounds_is_kept_inside_the_viewport() {
        let origin = NetworkNode::new(Node::Edge, (0., 0.).into());
        let destination = NetworkNode::new(Node::Edge, (100., 100.).into());
        let track_id = TrackId::from("track-1");
        let route = Route::new("route-1".to_string(), None, BTreeSet::from([track_id]));
        let metro_map = MetroMap::new(
            "map",
            vec![origin.clone(), destination.clone()],
            vec![Line::new("line-a", "A", "#ff0000", vec![route])],
            vec![Track::new(
                "track-1",
                origin.id().clone(),
                destination.id().clone(),
                vec![(50., -50.).into()],
            )],
        );

        let svg = metro_map
            .to_svg(&SvgOptions {
                width: Some(200.),
                padding: Some(20.),
                ..Default::default()
            })
            .unwrap_or_else(|error| panic!("{error}"))
            .svg;

        assert!(svg.contains("Q 100 30 117.88854 83.665634"));
    }

    #[test]
    fn shared_axis_aligned_tracks_have_visible_lane_spacing() {
        let first = NetworkNode::new(Node::Edge, (0., 0.).into());
        let corner = NetworkNode::new(Node::Edge, (100., 0.).into());
        let last = NetworkNode::new(Node::Edge, (100., 100.).into());
        let track_ids = BTreeSet::from([TrackId::from("track-1"), TrackId::from("track-2")]);
        let route = || Route::new("route-1".to_string(), None, track_ids.clone());
        let metro_map = MetroMap::new(
            "map",
            vec![first.clone(), corner.clone(), last.clone()],
            vec![
                Line::new("line-a", "A", "#ff0000", vec![route()]),
                Line::new("line-b", "B", "#0000ff", vec![route()]),
            ],
            vec![
                Track::new("track-1", first.id().clone(), corner.id().clone(), vec![]),
                Track::new("track-2", corner.id().clone(), last.id().clone(), vec![]),
            ],
        );

        let svg = metro_map
            .to_svg(&SvgOptions {
                width: Some(200.),
                padding: Some(20.),
                ..Default::default()
            })
            .unwrap_or_else(|error| panic!("{error}"))
            .svg;
        let path_data = svg
            .lines()
            .filter_map(|line| line.split_once(r#" d=""#).map(|(_, rest)| rest))
            .map(|rest| rest.split('"').next().unwrap())
            .collect::<Vec<_>>();
        let coordinates = |path: &str| {
            path.split_whitespace()
                .filter_map(|value| value.parse::<f32>().ok())
                .collect::<Vec<_>>()
        };
        let horizontal_a = coordinates(path_data[0]);
        let horizontal_b = coordinates(path_data[1]);
        let vertical_a = coordinates(path_data[2]);
        let vertical_b = coordinates(path_data[3]);

        assert!((horizontal_a[1] - horizontal_b[1]).abs() > TRACK_STROKE_WIDTH);
        assert!((vertical_a[2] - vertical_b[2]).abs() > TRACK_STROKE_WIDTH);
    }
}
