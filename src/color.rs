//! Shared colormaps used across `libgaudi` demos.

/// Smooth blackbody-like curvature heat ramp: blue -> slate -> amber -> crimson.
pub fn heat_color(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    let r = (0.18 + 1.35 * t).clamp(0.0, 1.0);
    let g = (0.28 + 1.15 * t - 1.10 * t * t).clamp(0.0, 1.0);
    let b = (0.68 - 0.58 * t).clamp(0.0, 1.0);
    [r, g, b]
}

/// Fast-winding field colormap: warm cream outside to deep teal-blue inside.
pub fn winding_color(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    let r = (0.96 - 0.78 * t + 0.35 * t * t * t).clamp(0.0, 1.0);
    let g = (0.95 - 0.55 * t).clamp(0.0, 1.0);
    let b = (0.93 - 0.15 * t - 0.40 * t * t).clamp(0.0, 1.0);
    [r, g, b]
}

/// Signed distance field colormap with subtle contour bands.
pub fn sdf_color(t: f32) -> [f32; 3] {
    let s = t.clamp(0.0, 1.0) * 2.0 - 1.0;
    let band = 0.88 + 0.12 * (s * 28.0).sin();
    if s < 0.0 {
        [
            ((0.20 + 0.55 * (1.0 + s)) * band).clamp(0.0, 1.0),
            ((0.45 + 0.42 * (1.0 + s)) * band).clamp(0.0, 1.0),
            (0.85 * band).clamp(0.0, 1.0),
        ]
    } else {
        [
            (0.95 * band).clamp(0.0, 1.0),
            ((0.85 - 0.40 * s) * band).clamp(0.0, 1.0),
            ((0.78 - 0.52 * s) * band).clamp(0.0, 1.0),
        ]
    }
}

/// Convert HSV (`h` in `[0, 1)`, `s, v` in `[0, 1]`) to linear-ish RGB.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h - h.floor();
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}
