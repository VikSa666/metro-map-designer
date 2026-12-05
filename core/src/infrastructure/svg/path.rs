use crate::SvgPoint;
use std::fmt;

pub struct SvgPath {
    pub commands: Vec<PathCommand>,
    pub fill: String,
    pub stroke: String,
    pub stroke_width: f64,
    pub stroke_linecap: String,
    pub stroke_linejoin: String,
    pub path_length: Option<f64>,
}

impl fmt::Display for SvgPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<path d=\"")?;
        for (index, command) in self.commands.iter().enumerate() {
            if index != 0 {
                f.write_str(" ")?;
            }
            write!(f, "{command}")?;
        }
        write!(
            f,
            "\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",
            self.fill, self.stroke, self.stroke_width, self.stroke_linecap, self.stroke_linejoin
        )?;
        if let Some(path_length) = self.path_length {
            write!(f, " pathLength=\"{path_length}\"")?;
        }
        f.write_str(" />")
    }
}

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
