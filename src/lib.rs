//! Pure-Rust demo contract, immediate-mode [`GeometryLogger`], orbit camera, and colormaps.

pub mod camera;
pub mod color;
pub mod demo;
pub mod geometry;

pub use camera::{CameraHint, OrbitCamera};
pub use color::{heat_color, hsv_to_rgb, sdf_color, winding_color};
pub use demo::{Citation, Demo, ParamDesc, ParamKind, ParamOption, ParamValue};
pub use geometry::{
    compute_smooth_normals, BBox, GeometryLogger, LineInstance, MeshVert, ScreenLine, SliceQuad,
    SphereInstance, TorusInstance, TransTri, TransVert,
};
