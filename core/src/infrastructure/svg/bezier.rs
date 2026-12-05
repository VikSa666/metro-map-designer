use super::PathCommand;
use crate::SvgPoint;

/// Basic Bezier curve computation of control and exit points
/// and outputed as Quadratic Path Command [`PathCommand::QuadraticTo`]
pub(super) fn rounded_polyline(points: &[SvgPoint], radius: f32) -> Vec<PathCommand> {
    let Some(&first) = points.first() else {
        return Vec::new();
    };

    let mut commands = vec![PathCommand::MoveTo(first)];

    if radius <= 0.0 || points.len() < 3 {
        commands.extend(points.iter().skip(1).copied().map(PathCommand::LineTo));
        return commands;
    }

    for i in 1..points.len() - 1 {
        let a = points[i - 1];
        let b = points[i];
        let c = points[i + 1];

        // Unit vectors A -> B and B -> C.
        let incoming_x = b.x() - a.x();
        let incoming_y = b.y() - a.y();
        let outgoing_x = c.x() - b.x();
        let outgoing_y = c.y() - b.y();
        let incoming_length = incoming_x.hypot(incoming_y);
        let outgoing_length = outgoing_x.hypot(outgoing_y);

        if incoming_length == 0.0 || outgoing_length == 0.0 {
            continue;
        }

        let incoming_x = incoming_x / incoming_length;
        let incoming_y = incoming_y / incoming_length;
        let outgoing_x = outgoing_x / outgoing_length;
        let outgoing_y = outgoing_y / outgoing_length;

        // The turning angle is the angle between the two forward vectors.
        let theta = (incoming_x * outgoing_x + incoming_y * outgoing_y)
            .clamp(-1.0, 1.0)
            .acos();
        const ANGLE_EPSILON: f32 = 1e-3;
        if theta <= ANGLE_EPSILON || std::f32::consts::PI - theta <= ANGLE_EPSILON {
            commands.push(PathCommand::LineTo(b));
            continue;
        }

        let distance =
            (radius * (theta / 2.0).tan()).min(incoming_length.min(outgoing_length) / 2.0);

        let entry = SvgPoint::new(b.x() - incoming_x * distance, b.y() - incoming_y * distance);
        let exit = SvgPoint::new(b.x() + outgoing_x * distance, b.y() + outgoing_y * distance);

        commands.push(PathCommand::LineTo(entry));
        commands.push(PathCommand::QuadraticTo {
            control: b,
            end: exit,
        });
    }

    commands.push(PathCommand::LineTo(*points.last().unwrap()));
    commands
}
