//! Declarative parameter schema and [`Demo`] trait for all `libgaudi` interactive demos.

use crate::{CameraHint, GeometryLogger};

/// Paper or book attribution displayed beneath a demo caption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Citation {
    pub label: String,
    pub url: String,
}

impl Citation {
    pub fn new(label: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            url: url.into(),
        }
    }
}

/// Option item for a [`ParamKind::Select`] control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamOption {
    pub value: String,
    pub label: String,
}

impl ParamOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// UI control kind and bounds for a demo parameter.
#[derive(Clone, Debug, PartialEq)]
pub enum ParamKind {
    Slider {
        min: f64,
        max: f64,
        step: f64,
        value: f64,
    },
    Toggle {
        value: bool,
    },
    Select {
        options: Vec<ParamOption>,
        value: String,
    },
    Text {
        value: String,
        placeholder: String,
    },
    Action {
        label: String,
    },
}

/// Dynamic parameter value passed to [`Demo::set_param`].
#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Float(f64),
    Bool(bool),
    Text(String),
    Trigger,
}

/// Self-describing parameter metadata rendered generically by the viewer shell.
#[derive(Clone, Debug, PartialEq)]
pub struct ParamDesc {
    pub key: String,
    pub label: String,
    pub kind: ParamKind,
}

impl ParamDesc {
    pub fn slider(key: &str, label: &str, min: f64, max: f64, step: f64, value: f64) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Slider {
                min,
                max,
                step,
                value,
            },
        }
    }

    pub fn toggle(key: &str, label: &str, value: bool) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Toggle { value },
        }
    }

    pub fn select(key: &str, label: &str, options: Vec<ParamOption>, value: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Select {
                options,
                value: value.to_string(),
            },
        }
    }

    pub fn text(key: &str, label: &str, value: &str, placeholder: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Text {
                value: value.to_string(),
                placeholder: placeholder.to_string(),
            },
        }
    }

    pub fn action(key: &str, label: &str) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            kind: ParamKind::Action {
                label: label.to_string(),
            },
        }
    }
}

/// Common interface implemented by every live `libgaudi` demo.
pub trait Demo {
    fn id(&self) -> &'static str;
    fn suite(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn caption(&self) -> String;

    fn citations(&self) -> Vec<Citation> {
        Vec::new()
    }

    fn default_camera(&self) -> CameraHint {
        CameraHint::default()
    }

    fn is_animated(&self) -> bool {
        true
    }

    fn params(&self) -> Vec<ParamDesc> {
        Vec::new()
    }

    /// Update a parameter. Returns `true` if the scene geometry or UI schema changed.
    fn set_param(&mut self, _key: &str, _value: ParamValue) -> bool {
        false
    }

    /// Reset simulation state to initial conditions.
    fn reset(&mut self);

    /// Advance simulation by `dt_sec`. Returns `true` if geometry changed.
    fn step(&mut self, dt_sec: f32) -> bool;

    /// Emit immediate-mode geometry for the current frame.
    fn draw(&self, g: &mut GeometryLogger);
}
