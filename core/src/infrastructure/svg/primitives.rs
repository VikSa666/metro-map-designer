use crate::SvgPoint;
use std::fmt;

pub enum Primitive {
    Path(SvgPath),
    Circle(SvgCircle),
    Text(SvgText),
}

pub(super) struct SvgPath {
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

impl SvgPath {
    pub fn new(
        fill: String,
        stroke: String,
        stroke_width: f64,
        stroke_linecap: String,
        stroke_linejoin: String,
        path_length: Option<f64>,
    ) -> Self {
        Self {
            commands: Vec::new(),
            fill,
            stroke,
            stroke_width,
            stroke_linecap,
            stroke_linejoin,
            path_length,
        }
    }

    pub fn with_commands(mut self, commands: Vec<PathCommand>) -> Self {
        self.commands = commands;
        self
    }
}

pub(super) enum PathCommand {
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

pub(super) struct SvgCircle {
    cx: f32,
    cy: f32,
    radius: f32,
    fill: String,
    stroke: Option<(String, f32)>,
}

impl SvgCircle {
    pub fn new(cx: f32, cy: f32, radius: f32, fill: String, stroke: Option<(String, f32)>) -> Self {
        Self {
            cx,
            cy,
            radius,
            fill,
            stroke,
        }
    }
}

impl std::fmt::Display for SvgCircle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some((stroke, stroke_width)) = &self.stroke {
            writeln!(
                f,
                r#"<circle cx="{}" cy="{}" r="{}" fill="{}" stroke="{}" stroke-width="{}" />"#,
                self.cx, self.cy, self.radius, self.fill, stroke, stroke_width
            )
        } else {
            writeln!(
                f,
                r#"<circle cx="{}" cy="{}" r="{}" fill="{}" />"#,
                self.cx, self.cy, self.radius, self.fill
            )
        }
    }
}

pub(super) struct SvgText {
    pub x: f64,
    pub y: f64,
    pub text: String,
    pub font_family: String,
    pub font_size: f64,
    pub font_weight: Option<String>,
    pub fill: String,
    pub stroke: Option<(String, f64)>,
    pub text_anchor: Option<String>,
    pub dominant_baseline: Option<String>,
    pub transform: Option<String>,
}

impl SvgText {
    pub fn new(
        x: f64,
        y: f64,
        text: String,
        font_family: String,
        font_size: f64,
        fill: String,
    ) -> Self {
        Self {
            x,
            y,
            text,
            font_family,
            font_size,
            font_weight: None,
            fill,
            stroke: None,
            text_anchor: None,
            dominant_baseline: None,
            transform: None,
        }
    }
}

impl fmt::Display for SvgText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            r#"<text x="{}" y="{}" font-family="{}" font-size="{}" fill="{}""#,
            self.x, self.y, self.font_family, self.font_size, self.fill
        )?;
        if let Some(font_weight) = &self.font_weight {
            write!(f, r#" font-weight="{font_weight}""#)?;
        }
        if let Some((stroke, stroke_width)) = &self.stroke {
            write!(f, r#" stroke="{stroke}" stroke-width="{stroke_width}""#)?;
        }
        if let Some(text_anchor) = &self.text_anchor {
            write!(f, r#" text-anchor="{text_anchor}""#)?;
        }
        if let Some(dominant_baseline) = &self.dominant_baseline {
            write!(f, r#" dominant-baseline="{dominant_baseline}""#)?;
        }
        if let Some(transform) = &self.transform {
            write!(f, r#" transform="{transform}""#)?;
        }
        write!(f, ">{}</text>", self.text)
    }
}
