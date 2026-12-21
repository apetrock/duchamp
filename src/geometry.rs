//! Immediate-mode [`GeometryLogger`] mirroring `gaudi::geometry_logger` without global state.

use std::collections::HashSet;

/// Opaque triangle-list vertex (position + normal + RGB color).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVert {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

/// Transparent triangle vertex (position + normal + RGBA color).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransVert {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
}

/// Transparent triangle with cached centroid for depth sorting and slice splitting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransTri {
    pub v: [TransVert; 3],
    pub centroid: [f32; 3],
}

/// Instanced 3D capsule-egg segment (matches `lewitt::debug_line_buffer`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineInstance {
    pub p0: [f32; 3],
    pub p1: [f32; 3],
    pub color: [f32; 3],
    pub radius: f32,
}

/// Instanced 3D sphere (matches `lewitt::debug_sphere_buffer`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SphereInstance {
    pub center: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
}

/// Instanced 3D torus (matches `lewitt::debug_torus_buffer`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TorusInstance {
    pub center: [f32; 3],
    pub axis: [f32; 3],
    pub major_radius: f32,
    pub minor_radius: f32,
    pub color: [f32; 3],
}

/// Instanced screen-space thick line segment (depth-tested, exact pixel width).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenLine {
    pub p0: [f32; 3],
    pub p1: [f32; 3],
    pub color: [f32; 4],
    pub width_px: f32,
}

/// Textured cross-section quad rendered in the overlay pass.
#[derive(Clone, Debug)]
pub struct SliceQuad {
    /// Four quad corners in order `[(-x,-z), (+x,-z), (+x,+z), (-x,+z)]`.
    pub corners: [[f32; 3]; 4],
    /// Optional Y plane used to split translucent meshes into far/near halves around the slice.
    pub plane_y: Option<f32>,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub alpha: f32,
}

/// Axis-aligned bounding box accumulated by [`GeometryLogger`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub valid: bool,
}

impl Default for BBox {
    fn default() -> Self {
        Self {
            min: [f32::INFINITY; 3],
            max: [f32::NEG_INFINITY; 3],
            valid: false,
        }
    }
}

impl BBox {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn expand_point(&mut self, p: [f32; 3]) {
        if !p[0].is_finite() || !p[1].is_finite() || !p[2].is_finite() {
            return;
        }
        if !self.valid {
            self.min = p;
            self.max = p;
            self.valid = true;
            return;
        }
        for (k, &pk) in p.iter().enumerate() {
            self.min[k] = self.min[k].min(pk);
            self.max[k] = self.max[k].max(pk);
        }
    }

    pub fn expand_sphere(&mut self, c: [f32; 3], r: f32) {
        if !r.is_finite() || r < 0.0 {
            return;
        }
        self.expand_point([c[0] - r, c[1] - r, c[2] - r]);
        self.expand_point([c[0] + r, c[1] + r, c[2] + r]);
    }

    pub fn center(&self) -> [f32; 3] {
        if !self.valid {
            return [0.0; 3];
        }
        [
            0.5 * (self.min[0] + self.max[0]),
            0.5 * (self.min[1] + self.max[1]),
            0.5 * (self.min[2] + self.max[2]),
        ]
    }

    pub fn radius(&self) -> f32 {
        if !self.valid {
            return 1.0;
        }
        let dx = self.max[0] - self.min[0];
        let dy = self.max[1] - self.min[1];
        let dz = self.max[2] - self.min[2];
        0.5 * (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4)
    }
}

/// Per-frame immediate-mode geometry accumulator consumed by `vermeer::Renderer`.
#[derive(Clone, Debug, Default)]
pub struct GeometryLogger {
    pub mesh_verts: Vec<MeshVert>,
    pub trans_tris: Vec<TransTri>,
    pub lines: Vec<LineInstance>,
    pub spheres: Vec<SphereInstance>,
    pub tori: Vec<TorusInstance>,
    pub screen_lines: Vec<ScreenLine>,
    pub slice_quad: Option<SliceQuad>,
    pub bbox: BBox,
}

impl GeometryLogger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.mesh_verts.clear();
        self.trans_tris.clear();
        self.lines.clear();
        self.spheres.clear();
        self.tori.clear();
        self.screen_lines.clear();
        self.slice_quad = None;
        self.bbox.reset();
    }

    pub fn tri_opaque(&mut self, p: [[f32; 3]; 3], n: [[f32; 3]; 3], c: [[f32; 3]; 3]) {
        for i in 0..3 {
            self.bbox.expand_point(p[i]);
            self.mesh_verts.push(MeshVert {
                pos: p[i],
                normal: normalize_or_up(n[i]),
                color: c[i],
            });
        }
    }

    pub fn tri_transparent(&mut self, p: [[f32; 3]; 3], n: [[f32; 3]; 3], c: [[f32; 4]; 3]) {
        for pt in &p {
            self.bbox.expand_point(*pt);
        }
        let centroid = [
            (p[0][0] + p[1][0] + p[2][0]) / 3.0,
            (p[0][1] + p[1][1] + p[2][1]) / 3.0,
            (p[0][2] + p[1][2] + p[2][2]) / 3.0,
        ];
        self.trans_tris.push(TransTri {
            v: [
                TransVert {
                    pos: p[0],
                    normal: normalize_or_up(n[0]),
                    color: c[0],
                },
                TransVert {
                    pos: p[1],
                    normal: normalize_or_up(n[1]),
                    color: c[1],
                },
                TransVert {
                    pos: p[2],
                    normal: normalize_or_up(n[2]),
                    color: c[2],
                },
            ],
            centroid,
        });
    }

    pub fn mesh(&mut self, pos: &[[f32; 3]], nor: &[[f32; 3]], col: &[[f32; 3]], idx: &[u32]) {
        let nv = pos.len();
        self.mesh_verts.reserve(idx.len());
        for tri in idx.as_chunks::<3>().0 {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= nv || i1 >= nv || i2 >= nv {
                continue;
            }
            self.tri_opaque(
                [pos[i0], pos[i1], pos[i2]],
                [nor[i0], nor[i1], nor[i2]],
                [col[i0], col[i1], col[i2]],
            );
        }
    }

    /// Emit an opaque indexed triangle mesh with smooth normals (`crease_cos = None`)
    /// or crease-preserving per-corner normals (`crease_cos = Some(cos_threshold)`).
    pub fn mesh_auto_normals(
        &mut self,
        pos: &[[f32; 3]],
        idx: &[u32],
        col: &[[f32; 3]],
        crease_cos: Option<f32>,
    ) {
        let nv = pos.len();
        if nv == 0 || idx.len() < 3 {
            return;
        }
        let mut vn = vec![[0.0_f32; 3]; nv];
        let mut fn_list = Vec::with_capacity(idx.len() / 3);
        for tri in idx.as_chunks::<3>().0 {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= nv || i1 >= nv || i2 >= nv {
                fn_list.push([0.0, 1.0, 0.0]);
                continue;
            }
            let fn_raw = tri_normal_raw(pos[i0], pos[i1], pos[i2]);
            for i in [i0, i1, i2] {
                vn[i][0] += fn_raw[0];
                vn[i][1] += fn_raw[1];
                vn[i][2] += fn_raw[2];
            }
            fn_list.push(normalize_or_up(fn_raw));
        }
        for n in &mut vn {
            *n = normalize_or_up(*n);
        }
        self.mesh_verts.reserve(idx.len());
        for (fi, tri) in idx.as_chunks::<3>().0.iter().enumerate() {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= nv || i1 >= nv || i2 >= nv {
                continue;
            }
            let f_n = fn_list[fi];
            let corners = [i0, i1, i2];
            let ns = match crease_cos {
                None => [vn[i0], vn[i1], vn[i2]],
                Some(thresh) => corners.map(|ci| {
                    let s = vn[ci];
                    if dot3(s, f_n) > thresh {
                        s
                    } else {
                        f_n
                    }
                }),
            };
            self.tri_opaque(
                [pos[i0], pos[i1], pos[i2]],
                ns,
                [col[i0], col[i1], col[i2]],
            );
        }
    }

    pub fn mesh_transparent(
        &mut self,
        pos: &[[f32; 3]],
        nor: &[[f32; 3]],
        col_rgba: &[[f32; 4]],
        idx: &[u32],
    ) {
        let nv = pos.len();
        self.trans_tris.reserve(idx.len() / 3);
        for tri in idx.as_chunks::<3>().0 {
            let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= nv || i1 >= nv || i2 >= nv {
                continue;
            }
            self.tri_transparent(
                [pos[i0], pos[i1], pos[i2]],
                [nor[i0], nor[i1], nor[i2]],
                [col_rgba[i0], col_rgba[i1], col_rgba[i2]],
            );
        }
    }

    pub fn line(&mut self, p0: [f32; 3], p1: [f32; 3], color: [f32; 3], radius: f32) {
        let d2 = dist2(p0, p1);
        if !d2.is_finite() || d2 < 1e-12 || radius <= 0.0 {
            return;
        }
        self.bbox.expand_sphere(p0, radius);
        self.bbox.expand_sphere(p1, radius);
        self.lines.push(LineInstance {
            p0,
            p1,
            color,
            radius,
        });
    }

    pub fn polyline(&mut self, pts: &[[f32; 3]], closed: bool, color: [f32; 3], radius: f32) {
        if pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            self.line(w[0], w[1], color, radius);
        }
        if closed && pts.len() > 2 {
            self.line(pts[pts.len() - 1], pts[0], color, radius);
        }
    }

    pub fn polyline_colored(
        &mut self,
        pts: &[[f32; 3]],
        colors: &[[f32; 3]],
        closed: bool,
        radius: f32,
    ) {
        let n = pts.len().min(colors.len());
        if n < 2 {
            return;
        }
        for i in 0..(n - 1) {
            let c = avg3(colors[i], colors[i + 1]);
            self.line(pts[i], pts[i + 1], c, radius);
        }
        if closed && n > 2 {
            let c = avg3(colors[n - 1], colors[0]);
            self.line(pts[n - 1], pts[0], c, radius);
        }
    }

    pub fn sphere(&mut self, center: [f32; 3], radius: f32, color: [f32; 3]) {
        if radius <= 0.0 || !radius.is_finite() {
            return;
        }
        self.bbox.expand_sphere(center, radius);
        self.spheres.push(SphereInstance {
            center,
            radius,
            color,
        });
    }

    pub fn torus(
        &mut self,
        center: [f32; 3],
        axis: [f32; 3],
        major_radius: f32,
        minor_radius: f32,
        color: [f32; 3],
    ) {
        self.bbox
            .expand_sphere(center, major_radius.abs() + minor_radius.abs());
        self.tori.push(TorusInstance {
            center,
            axis: normalize_or_up(axis),
            major_radius,
            minor_radius,
            color,
        });
    }

    pub fn screen_line(&mut self, p0: [f32; 3], p1: [f32; 3], color: [f32; 4], width_px: f32) {
        let d2 = dist2(p0, p1);
        if !d2.is_finite() || d2 < 1e-12 || width_px <= 0.0 {
            return;
        }
        self.bbox.expand_point(p0);
        self.bbox.expand_point(p1);
        self.screen_lines.push(ScreenLine {
            p0,
            p1,
            color,
            width_px,
        });
    }

    pub fn screen_polyline(
        &mut self,
        pts: &[[f32; 3]],
        closed: bool,
        color: [f32; 4],
        width_px: f32,
    ) {
        if pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            self.screen_line(w[0], w[1], color, width_px);
        }
        if closed && pts.len() > 2 {
            self.screen_line(pts[pts.len() - 1], pts[0], color, width_px);
        }
    }

    /// Emit deduplicated undirected wireframe edges from an indexed triangle mesh.
    pub fn wireframe(&mut self, pos: &[[f32; 3]], idx: &[u32], color: [f32; 4], width_px: f32) {
        let nv = pos.len();
        let mut seen: HashSet<(u32, u32)> = HashSet::with_capacity(idx.len());
        for tri in idx.as_chunks::<3>().0 {
            let pairs = [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])];
            for (a, b) in pairs {
                let key = if a < b { (a, b) } else { (b, a) };
                if (key.0 as usize) < nv && (key.1 as usize) < nv && seen.insert(key) {
                    self.screen_line(pos[key.0 as usize], pos[key.1 as usize], color, width_px);
                }
            }
        }
    }

    pub fn slice_quad(&mut self, quad: SliceQuad) {
        for c in &quad.corners {
            self.bbox.expand_point(*c);
        }
        self.slice_quad = Some(quad);
    }
}

/// Compute smooth area-weighted vertex normals for an indexed triangle mesh.
pub fn compute_smooth_normals(pos: &[[f32; 3]], idx: &[u32]) -> Vec<[f32; 3]> {
    let nv = pos.len();
    let mut nor = vec![[0.0_f32; 3]; nv];
    for tri in idx.as_chunks::<3>().0 {
        let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if i0 >= nv || i1 >= nv || i2 >= nv {
            continue;
        }
        let fn_raw = tri_normal_raw(pos[i0], pos[i1], pos[i2]);
        for i in [i0, i1, i2] {
            nor[i][0] += fn_raw[0];
            nor[i][1] += fn_raw[1];
            nor[i][2] += fn_raw[2];
        }
    }
    for n in &mut nor {
        *n = normalize_or_up(*n);
    }
    nor
}

fn tri_normal_raw(p0: [f32; 3], p1: [f32; 3], p2: [f32; 3]) -> [f32; 3] {
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let dz = b[2] - a[2];
    dx * dx + dy * dy + dz * dz
}

fn avg3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        0.5 * (a[0] + b[0]),
        0.5 * (a[1] + b[1]),
        0.5 * (a[2] + b[2]),
    ]
}

fn normalize_or_up(v: [f32; 3]) -> [f32; 3] {
    let l = dot3(v, v).sqrt();
    if l > 1e-12 && l.is_finite() {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 1.0, 0.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CameraHint, OrbitCamera};

    #[test]
    fn logger_bbox_crease_and_wireframe_dedup() {
        let mut g = GeometryLogger::new();
        // Two triangles sharing edge (0, 2) at a 90-degree crease.
        let pos = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
        ];
        let idx = [0, 2, 1, 0, 3, 2];
        let col = [[0.5; 3]; 4];
        g.mesh_auto_normals(&pos, &idx, &col, Some(0.80));
        assert_eq!(g.mesh_verts.len(), 6);
        // Crease preserved: corner 0 on tri 0 points +Y, corner 0 on tri 1 points -X/+X.
        assert!(g.mesh_verts[0].normal[1] > 0.9, "n0 = {:?}", g.mesh_verts[0].normal);
        assert!(g.mesh_verts[3].normal[0].abs() > 0.9, "n3 = {:?}", g.mesh_verts[3].normal);

        g.wireframe(&pos, &idx, [0.0, 0.0, 0.0, 1.0], 1.0);
        // 2 triangles share 1 edge => 5 unique undirected edges.
        assert_eq!(g.screen_lines.len(), 5);
        assert!(g.bbox.valid);
        assert_eq!(g.bbox.min, [0.0, 0.0, 0.0]);
        assert_eq!(g.bbox.max, [1.0, 1.0, 1.0]);
    }

    #[test]
    fn orbit_camera_depth_range_is_zero_to_one() {
        let cam = OrbitCamera::from_hint(CameraHint {
            yaw: 0.0,
            pitch: 0.0,
            dist: 4.0,
            target: [0.0, 0.0, 0.0],
        });
        let p = cam.proj_matrix_zo(1.5);
        let v = cam.view_matrix();
        let mul = |m: [[f32; 4]; 4], x: [f32; 4]| -> [f32; 4] {
            [
                m[0][0] * x[0] + m[1][0] * x[1] + m[2][0] * x[2] + m[3][0] * x[3],
                m[0][1] * x[0] + m[1][1] * x[1] + m[2][1] * x[2] + m[3][1] * x[3],
                m[0][2] * x[0] + m[1][2] * x[1] + m[2][2] * x[2] + m[3][2] * x[3],
                m[0][3] * x[0] + m[1][3] * x[1] + m[2][3] * x[2] + m[3][3] * x[3],
            ]
        };
        let cv = mul(v, [0.0, 0.0, 0.0, 1.0]);
        let cc = mul(p, cv);
        let z_ndc = cc[2] / cc[3];
        assert!(z_ndc > 0.0 && z_ndc < 1.0, "expected z_ndc in (0, 1), got {z_ndc}");
    }
}
