use crate::SvgPoint;
use std::fmt;

pub enum PathCommand {
    MoveTo(SvgPoint),
    LineTo(SvgPoint),
    QuadraticTo { control: SvgPoint, end: SvgPoint },
}

impl fmt::Display for PathCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MoveTo(point) => write!(f, "M {} {}", point.x(), point.y()),
            Self::LineTo(point) => write!(f, "L {} {}", point.x(), point.y()),
            Self::QuadraticTo { control, end } => {
                write!(
                    f,
                    "Q {} {} {} {}",
                    control.x(),
                    control.y(),
                    end.x(),
                    end.y()
                )
            }
        }
    }
}
