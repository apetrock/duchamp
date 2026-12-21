//! Orbit camera with right-handed WebGPU `[0, 1]` depth projection.

/// Default camera framing supplied by each [`crate::Demo`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraHint {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: [f32; 3],
}

impl Default for CameraHint {
    fn default() -> Self {
        Self {
            yaw: 0.55,
            pitch: 0.38,
            dist: 3.4,
            target: [0.0, 0.0, 0.0],
        }
    }
}

/// Interactive orbital camera.
#[derive(Clone, Copy, Debug)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: [f32; 3],
    pub fov_y_rad: f32,
    pub near: f32,
    pub far: f32,
    home: CameraHint,
}

impl OrbitCamera {
    pub fn from_hint(hint: CameraHint) -> Self {
        Self {
            yaw: hint.yaw,
            pitch: hint.pitch,
            dist: hint.dist.max(0.25),
            target: hint.target,
            fov_y_rad: 42.0_f32.to_radians(),
            near: 0.05,
            far: 80.0,
            home: hint,
        }
    }

    pub fn set_home(&mut self, hint: CameraHint) {
        self.home = hint;
        self.reset();
    }

    pub fn reset(&mut self) {
        self.yaw = self.home.yaw;
        self.pitch = self.home.pitch;
        self.dist = self.home.dist.max(0.25);
        self.target = self.home.target;
    }

    pub fn orbit(&mut self, dx_px: f32, dy_px: f32) {
        self.yaw -= dx_px * 0.008;
        self.pitch = (self.pitch + dy_px * 0.008).clamp(-1.48, 1.48);
    }

    pub fn zoom(&mut self, delta: f32) {
        let factor = (1.0 + delta * 0.0012).clamp(0.75, 1.35);
        self.dist = (self.dist * factor).clamp(0.45, 28.0);
    }

    pub fn spin_step(&mut self, dt_sec: f32) {
        let dt = dt_sec.clamp(0.0, 0.1);
        self.yaw += 0.32 * dt;
    }

    pub fn eye(&self) -> [f32; 3] {
        let cp = self.pitch.cos();
        [
            self.target[0] + self.dist * cp * self.yaw.sin(),
            self.target[1] + self.dist * self.pitch.sin(),
            self.target[2] + self.dist * cp * self.yaw.cos(),
        ]
    }

    /// Column-major right-handed look-at view matrix.
    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        let eye = self.eye();
        let t = self.target;
        let f = normalize3([t[0] - eye[0], t[1] - eye[1], t[2] - eye[2]]);
        let s = normalize3(cross3(f, [0.0, 1.0, 0.0]));
        let u = cross3(s, f);
        [
            [s[0], u[0], -f[0], 0.0],
            [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot3(s, eye), -dot3(u, eye), dot3(f, eye), 1.0],
        ]
    }

    /// Column-major right-handed perspective matrix with `[0, 1]` WebGPU depth range.
    pub fn proj_matrix_zo(&self, aspect: f32) -> [[f32; 4]; 4] {
        let aspect = aspect.max(0.05);
        let f = 1.0 / (0.5 * self.fov_y_rad).tan();
        let n = self.near;
        let far = self.far;
        let nf = 1.0 / (n - far);
        [
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, far * nf, -1.0],
            [0.0, 0.0, far * n * nf, 0.0],
        ]
    }
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = dot3(v, v).sqrt();
    if l > 1e-8 && l.is_finite() {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}
