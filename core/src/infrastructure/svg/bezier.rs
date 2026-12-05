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

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_point(actual: SvgPoint, expected_x: f32, expected_y: f32) {
        assert!((actual.x() - expected_x).abs() < 1e-5);
        assert!((actual.y() - expected_y).abs() < 1e-5);
    }

    #[test]
    fn empty_polyline_has_no_commands() {
        assert!(rounded_polyline(&[], 10.0).is_empty());
    }

    #[test]
    fn non_positive_radius_or_short_polyline_uses_lines() {
        let points = [
            SvgPoint::new(0.0, 0.0),
            SvgPoint::new(10.0, 0.0),
            SvgPoint::new(20.0, 0.0),
        ];

        let commands = rounded_polyline(&points, 0.0);

        assert_eq!(commands.len(), 3);
        assert!(matches!(commands[0], PathCommand::MoveTo(_)));
        assert!(matches!(commands[1], PathCommand::LineTo(_)));
        assert!(matches!(commands[2], PathCommand::LineTo(_)));

        let short = [SvgPoint::new(0.0, 0.0), SvgPoint::new(10.0, 0.0)];
        assert_eq!(rounded_polyline(&short, 10.0).len(), 2);
    }

    #[test]
    fn straight_polyline_is_not_curved() {
        let points = [
            SvgPoint::new(0.0, 0.0),
            SvgPoint::new(10.0, 0.0),
            SvgPoint::new(20.0, 0.0),
        ];

        let commands = rounded_polyline(&points, 10.0);

        assert_eq!(commands.len(), 3);
        assert!(matches!(commands[0], PathCommand::MoveTo(_)));
        assert!(
            matches!(commands[1], PathCommand::LineTo(point) if point == SvgPoint::new(10.0, 0.0))
        );
        assert!(
            matches!(commands[2], PathCommand::LineTo(point) if point == SvgPoint::new(20.0, 0.0))
        );
    }

    #[test]
    fn right_angle_is_replaced_by_quadratic_curve() {
        let points = [
            SvgPoint::new(0.0, 0.0),
            SvgPoint::new(10.0, 0.0),
            SvgPoint::new(10.0, 10.0),
        ];

        let commands = rounded_polyline(&points, 10.0);

        assert_eq!(commands.len(), 4);
        assert!(matches!(commands[0], PathCommand::MoveTo(_)));

        match &commands[1] {
            PathCommand::LineTo(point) => assert_point(*point, 5.0, 0.0),
            other => panic!("expected line entry, got {}", other),
        }

        match &commands[2] {
            PathCommand::QuadraticTo { control, end } => {
                assert_point(*control, 10.0, 0.0);
                assert_point(*end, 10.0, 5.0);
            }
            other => panic!("expected quadratic curve, got {}", other),
        }

        assert!(
            matches!(&commands[3], PathCommand::LineTo(point) if *point.x() == 10.0 && *point.y() == 10.0)
        );
    }

    #[test]
    fn radius_is_limited_by_adjacent_segment_lengths() {
        let points = [
            SvgPoint::new(0.0, 0.0),
            SvgPoint::new(2.0, 0.0),
            SvgPoint::new(2.0, 10.0),
        ];

        let commands = rounded_polyline(&points, 10.0);

        match &commands[1] {
            PathCommand::LineTo(point) => assert_point(*point, 1.0, 0.0),
            other => panic!("expected limited line entry, got {}", other),
        }

        match &commands[2] {
            PathCommand::QuadraticTo { end, .. } => assert_point(*end, 2.0, 1.0),
            other => panic!("expected limited quadratic curve, got {}", other),
        }
    }
}
