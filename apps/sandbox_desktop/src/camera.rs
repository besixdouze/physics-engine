//! The camera: it turns about a target with the mouse and flies with the keys.
//!
//! It works in `f64` and everything is drawn relative to the eye, so a scene at 4,000 m
//! (the edge of the working range) does not shake on the screen. This is the viewer's own
//! arithmetic; nothing here goes back into a world.

/// A point or a direction, metres, Y up.
pub type V3 = [f64; 3];

/// Half of the vertical field of view, radians.
const HALF_VIEW: f64 = 0.42;
/// Nothing nearer than this to the eye is drawn, metres.
const NEAR: f64 = 0.01;
/// The steepest look up or down, radians: just short of straight down.
const MAX_PITCH: f64 = 1.55;

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / dot(a, a).sqrt())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// What the camera looks at and turns about.
    pub target: V3,
    /// Turn about the vertical, radians. At 0 the camera stands on the +Z side.
    pub yaw: f64,
    /// Positive: the camera stands above the target, radians.
    pub pitch: f64,
    /// From the eye to the target, metres.
    pub distance: f64,
}

impl Camera {
    pub const fn new(target: V3, yaw: f64, pitch: f64, distance: f64) -> Camera {
        Camera {
            target,
            yaw,
            pitch,
            distance,
        }
    }

    /// Right, up and back, each of length 1. The camera looks against "back".
    pub fn axes(&self) -> [V3; 3] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let back = [sy * cp, sp, cy * cp];
        let right = [cy, 0.0, -sy];
        [right, cross(back, right), back]
    }

    pub fn eye(&self) -> V3 {
        add(self.target, scale(self.axes()[2], self.distance))
    }

    /// The mouse moved by so many points while it turns the camera.
    pub fn orbit(&mut self, dx: f64, dy: f64) {
        self.yaw -= dx * 0.006;
        self.pitch = (self.pitch + dy * 0.006).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// The mouse moved by so many points while it shifts the camera; `height` is the
    /// height of the picture in points. The target stays under the mouse.
    pub fn pan(&mut self, dx: f64, dy: f64, height: f64) {
        let metres = 2.0 * self.distance * HALF_VIEW.tan() / height.max(1.0);
        let [right, up, _] = self.axes();
        let shift = add(scale(right, -dx * metres), scale(up, dy * metres));
        self.target = add(self.target, shift);
    }

    /// Positive steps go nearer.
    pub fn zoom(&mut self, steps: f64) {
        self.distance = (self.distance * 0.88_f64.powf(steps)).clamp(0.05, 20_000.0);
    }

    /// Flies for `seconds`. `way` is right, up and forward, each from -1 to 1. The speed
    /// grows with the distance to the target, so that one key fits small and large scenes.
    pub fn fly(&mut self, way: V3, fast: bool, seconds: f64) {
        let [right, up, back] = self.axes();
        let speed = self.distance.max(0.5) * if fast { 4.0 } else { 1.0 };
        let direction = add(
            add(scale(right, way[0]), scale(up, way[1])),
            scale(back, -way[2]),
        );
        self.target = add(self.target, scale(direction, speed * seconds));
    }

    /// The matrix from positions **relative to the eye** to clip space, by columns, for a
    /// picture `aspect` times as wide as high. The depth is 1 at the near plane and goes
    /// to 0 far away ("reversed"), so there is no far plane and a 1 cm ball and a 100 m
    /// box can be in one picture.
    pub fn clip_from_eye(&self, aspect: f64) -> [[f32; 4]; 4] {
        let [right, up, back] = self.axes();
        let f = 1.0 / HALF_VIEW.tan();
        let column = |j: usize| {
            [
                (right[j] * f / aspect) as f32,
                (up[j] * f) as f32,
                0.0,
                -back[j] as f32,
            ]
        };
        [
            column(0),
            column(1),
            column(2),
            [0.0, 0.0, NEAR as f32, 0.0],
        ]
    }

    /// The direction, of length 1, from the eye through a point of the picture. `at` is
    /// from -1 to 1 to the right and up.
    pub fn direction_at(&self, at: [f64; 2], aspect: f64) -> V3 {
        let [right, up, back] = self.axes();
        let t = HALF_VIEW.tan();
        let aside = add(scale(right, at[0] * t * aspect), scale(up, at[1] * t));
        unit(sub(aside, back))
    }

    /// Where a point is in the picture, from -1 to 1 to the right and up, or `None` if it
    /// is behind the near plane.
    pub fn place(&self, point: V3, aspect: f64) -> Option<[f64; 2]> {
        let [right, up, back] = self.axes();
        let from_eye = sub(point, self.eye());
        let ahead = -dot(from_eye, back);
        let t = HALF_VIEW.tan();
        (ahead > NEAR).then(|| {
            [
                dot(from_eye, right) / (ahead * t * aspect),
                dot(from_eye, up) / (ahead * t),
            ]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cameras() -> Vec<Camera> {
        let mut all = Vec::new();
        for target in [[0.0; 3], [4000.0, -3990.0, 12.0]] {
            for yaw in [-2.5, 0.0, 0.7, 3.0] {
                for pitch in [-1.5, -0.4, 0.0, 1.1] {
                    for distance in [0.2, 5.0, 300.0] {
                        all.push(Camera::new(target, yaw, pitch, distance));
                    }
                }
            }
        }
        all
    }

    fn close(a: V3, b: V3, within: f64) -> bool {
        let d = sub(a, b);
        dot(d, d).sqrt() <= within
    }

    #[test]
    fn the_axes_are_right_handed_and_of_length_one() {
        for camera in cameras() {
            let [right, up, back] = camera.axes();
            for axis in [right, up, back] {
                assert!((dot(axis, axis) - 1.0).abs() < 1e-12);
            }
            assert!(close(cross(right, up), back, 1e-12));
            assert!(up[1] > 0.0, "up is up");
            // The target is straight ahead.
            let ahead = add(camera.eye(), scale(back, -camera.distance));
            assert!(close(ahead, camera.target, 1e-9));
        }
    }

    #[test]
    fn a_direction_and_a_place_are_each_others_inverse() {
        for camera in cameras() {
            for aspect in [0.6, 1.0, 1.9] {
                assert!(
                    camera
                        .place(camera.target, aspect)
                        .is_some_and(|at| at[0].abs() < 1e-9 && at[1].abs() < 1e-9)
                );
                for at in [[0.0, 0.0], [-0.9, 0.3], [1.0, 1.0], [0.2, -0.8]] {
                    let point = add(camera.eye(), scale(camera.direction_at(at, aspect), 17.0));
                    let back = camera.place(point, aspect).expect("in front");
                    assert!((back[0] - at[0]).abs() < 1e-9 && (back[1] - at[1]).abs() < 1e-9);
                    let behind = sub(camera.eye(), scale(camera.direction_at(at, aspect), 17.0));
                    assert_eq!(camera.place(behind, aspect), None);
                }
            }
        }
    }

    #[test]
    fn the_matrix_puts_a_point_where_place_says() {
        for camera in cameras() {
            let aspect = 1.6;
            let m = camera.clip_from_eye(aspect);
            for at in [[0.0, 0.0], [-0.9, 0.3], [0.2, -0.8]] {
                for far in [0.5, 40.0, 900.0] {
                    let p = scale(camera.direction_at(at, aspect), far);
                    let clip: Vec<f64> = (0..4)
                        .map(|row| {
                            (0..3).map(|j| f64::from(m[j][row]) * p[j]).sum::<f64>()
                                + f64::from(m[3][row])
                        })
                        .collect();
                    assert!(clip[3] > 0.0);
                    assert!((clip[0] / clip[3] - at[0]).abs() < 1e-5);
                    assert!((clip[1] / clip[3] - at[1]).abs() < 1e-5);
                    // Nearer is larger, inside 0 to 1.
                    let depth = clip[2] / clip[3];
                    assert!(depth > 0.0 && depth < 1.0);
                    assert!((depth * clip[3] - NEAR).abs() < 1e-7);
                }
            }
        }
    }

    #[test]
    fn moving_the_camera_does_what_the_names_say() {
        let start = Camera::new([1.0, 2.0, 3.0], 0.4, 0.3, 10.0);
        let mut camera = start;
        camera.orbit(100.0, 50.0);
        assert_eq!(camera.target, start.target);
        assert_eq!(camera.distance, start.distance);
        assert!(camera.yaw < start.yaw && camera.pitch > start.pitch);
        camera.orbit(0.0, 1.0e6);
        assert_eq!(camera.pitch, MAX_PITCH);

        let mut camera = start;
        camera.zoom(3.0);
        assert!(camera.distance < start.distance);
        camera.zoom(-3.0);
        assert!((camera.distance - start.distance).abs() < 1e-9);

        // One second forward at distance 10 is 10 m along the look.
        let mut camera = start;
        camera.fly([0.0, 0.0, 1.0], false, 1.0);
        let moved = sub(camera.target, start.target);
        assert!(close(moved, scale(start.axes()[2], -10.0), 1e-9));

        // A shift by the whole height of the picture: what was at the lower edge is now
        // in the middle.
        let mut camera = start;
        camera.pan(0.0, -600.0, 600.0);
        let before = add(
            start.target,
            scale(start.axes()[1], -2.0 * 10.0 * HALF_VIEW.tan()),
        );
        assert!(close(camera.target, before, 1e-9));
    }
}
