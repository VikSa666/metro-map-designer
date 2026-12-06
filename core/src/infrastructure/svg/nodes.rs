use std::collections::HashSet;

use crate::{
    domain::NetworkNode,
    errors::CustomError,
    infrastructure::svg::{
        escape_xml, primitives::SvgCircle, tracks::TRACK_STROKE_WIDTH, SvgViewport,
    },
    MetroMap,
};

impl MetroMap {
    pub(super) fn draw_nodes(&self, viewport: &SvgViewport) -> Result<Vec<SvgCircle>, CustomError> {
        let circles = self
            .nodes()
            .iter()
            .map(|node| self.draw_node(viewport, node))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(circles.into_iter().flatten().collect())
    }

    pub(super) fn draw_node(
        &self,
        viewport: &SvgViewport,
        node: &NetworkNode,
    ) -> Result<Option<SvgCircle>, CustomError> {
        if matches!(node.node(), crate::domain::Node::Edge) {
            return Ok(None);
        }

        let track_line_index = self.build_track_line_index();
        let mut line_ids = HashSet::new();
        for track in self.tracks() {
            if track.origin() == node.id() || track.destination() == node.id() {
                if let Some(lines) = track_line_index.get(track.id()) {
                    line_ids.extend(lines.iter().copied());
                }
            }
        }

        if line_ids.is_empty() {
            return Ok(None);
        }

        let (x, y) = viewport.transform(node.x() as f32, node.y() as f32);
        let circle = if line_ids.len() == 1 {
            let line = self
                .get_line(line_ids.iter().next().expect("one line id"))
                .ok_or_else(|| CustomError::LineIdNotFound {
                    id: line_ids.iter().next().expect("one line id").to_string(),
                })?;
            SvgCircle::new(
                x,
                y,
                TRACK_STROKE_WIDTH * 2.,
                escape_xml(&line.color().to_string()),
                None,
            )
        } else {
            SvgCircle::new(
                x,
                y,
                TRACK_STROKE_WIDTH * 2.,
                "white".to_string(),
                Some(("black".to_string(), TRACK_STROKE_WIDTH)),
            )
        };
        Ok(Some(circle))
    }
}
