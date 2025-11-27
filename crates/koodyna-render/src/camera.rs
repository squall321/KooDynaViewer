//! Camera system for 3D viewing.

use glam::{Mat4, Vec3};

/// Orbital camera for viewing 3D models.
///
/// Uses spherical coordinates (azimuth, elevation, distance) for orbit control.
#[derive(Debug, Clone)]
pub struct Camera {
    /// Target point the camera looks at
    pub target: Vec3,
    /// Distance from target
    pub distance: f32,
    /// Horizontal angle (radians)
    pub azimuth: f32,
    /// Vertical angle (radians)
    pub elevation: f32,
    /// Field of view (radians)
    pub fov: f32,
    /// Near clip plane
    pub near: f32,
    /// Far clip plane
    pub far: f32,
    /// Aspect ratio (width / height)
    pub aspect: f32,
}

impl Camera {
    /// Create a new camera with default settings.
    pub fn new() -> Self {
        Self {
            target: Vec3::ZERO,
            distance: 10.0,
            azimuth: 0.0,
            elevation: std::f32::consts::FRAC_PI_4, // 45 degrees
            fov: std::f32::consts::FRAC_PI_4,       // 45 degrees
            near: 0.1,
            far: 1000.0,
            aspect: 1.0,
        }
    }

    /// Set the aspect ratio.
    pub fn set_aspect(&mut self, width: f32, height: f32) {
        self.aspect = width / height;
    }

    /// Get the camera position in world space.
    pub fn position(&self) -> Vec3 {
        let x = self.distance * self.elevation.cos() * self.azimuth.sin();
        let y = self.distance * self.elevation.sin();
        let z = self.distance * self.elevation.cos() * self.azimuth.cos();
        self.target + Vec3::new(x, y, z)
    }

    /// Get the view matrix.
    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.position(), self.target, Vec3::Y)
    }

    /// Get the projection matrix.
    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov, self.aspect, self.near, self.far)
    }

    /// Get the combined view-projection matrix.
    pub fn view_projection_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    /// Orbit the camera around the target.
    pub fn orbit(&mut self, delta_azimuth: f32, delta_elevation: f32) {
        self.azimuth += delta_azimuth;
        self.elevation += delta_elevation;

        // Clamp elevation to avoid gimbal lock
        let limit = std::f32::consts::FRAC_PI_2 - 0.01;
        self.elevation = self.elevation.clamp(-limit, limit);
    }

    /// Pan the camera (move target in view plane).
    pub fn pan(&mut self, delta_x: f32, delta_y: f32) {
        let forward = (self.target - self.position()).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);

        self.target += right * delta_x + up * delta_y;
    }

    /// Zoom the camera (change distance).
    pub fn zoom(&mut self, factor: f32) {
        self.distance *= factor;
        self.distance = self.distance.clamp(0.1, 10000.0);
    }

    /// Fit the camera to view a bounding box.
    pub fn fit_to_bounds(&mut self, min: Vec3, max: Vec3) {
        let center = (min + max) * 0.5;
        let size = (max - min).length();

        self.target = center;
        self.distance = size * 1.5 / (self.fov * 0.5).tan();
    }

    /// Reset the camera to default view.
    pub fn reset(&mut self) {
        self.azimuth = 0.0;
        self.elevation = std::f32::consts::FRAC_PI_4;
    }

    /// Set to front view (looking along -Z).
    pub fn set_front_view(&mut self) {
        self.azimuth = 0.0;
        self.elevation = 0.0;
    }

    /// Set to back view (looking along +Z).
    pub fn set_back_view(&mut self) {
        self.azimuth = std::f32::consts::PI;
        self.elevation = 0.0;
    }

    /// Set to left view (looking along +X).
    pub fn set_left_view(&mut self) {
        self.azimuth = std::f32::consts::FRAC_PI_2;
        self.elevation = 0.0;
    }

    /// Set to right view (looking along -X).
    pub fn set_right_view(&mut self) {
        self.azimuth = -std::f32::consts::FRAC_PI_2;
        self.elevation = 0.0;
    }

    /// Set to top view (looking along -Y).
    pub fn set_top_view(&mut self) {
        self.azimuth = 0.0;
        self.elevation = std::f32::consts::FRAC_PI_2 - 0.01;
    }

    /// Set to bottom view (looking along +Y).
    pub fn set_bottom_view(&mut self) {
        self.azimuth = 0.0;
        self.elevation = -std::f32::consts::FRAC_PI_2 + 0.01;
    }

    /// Set to isometric view.
    pub fn set_isometric_view(&mut self) {
        self.azimuth = std::f32::consts::FRAC_PI_4;
        self.elevation = (1.0_f32 / 3.0_f32.sqrt()).atan(); // ~35.26 degrees
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}

/// Camera controller for handling user input.
#[derive(Debug, Clone)]
pub struct CameraController {
    /// Orbit sensitivity
    pub orbit_sensitivity: f32,
    /// Pan sensitivity
    pub pan_sensitivity: f32,
    /// Zoom sensitivity
    pub zoom_sensitivity: f32,
    /// Invert Y axis for orbit
    pub invert_y: bool,
}

impl CameraController {
    pub fn new() -> Self {
        Self {
            orbit_sensitivity: 0.005,
            pan_sensitivity: 0.01,
            zoom_sensitivity: 0.1,
            invert_y: false,
        }
    }

    /// Process orbit input (mouse drag with left button).
    pub fn process_orbit(&self, camera: &mut Camera, delta_x: f32, delta_y: f32) {
        let dy = if self.invert_y { delta_y } else { -delta_y };
        camera.orbit(
            -delta_x * self.orbit_sensitivity,
            dy * self.orbit_sensitivity,
        );
    }

    /// Process pan input (mouse drag with middle button).
    pub fn process_pan(&self, camera: &mut Camera, delta_x: f32, delta_y: f32) {
        let scale = camera.distance * self.pan_sensitivity;
        camera.pan(-delta_x * scale, delta_y * scale);
    }

    /// Process zoom input (mouse wheel).
    pub fn process_zoom(&self, camera: &mut Camera, delta: f32) {
        let factor = 1.0 + delta * self.zoom_sensitivity;
        camera.zoom(factor);
    }
}

impl Default for CameraController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_default() {
        let camera = Camera::new();
        assert_eq!(camera.target, Vec3::ZERO);
        assert_eq!(camera.distance, 10.0);
    }

    #[test]
    fn test_camera_position() {
        let mut camera = Camera::new();
        camera.azimuth = 0.0;
        camera.elevation = 0.0;
        camera.distance = 10.0;

        let pos = camera.position();
        // Should be along +Z axis from target
        assert!((pos.x).abs() < 0.001);
        assert!((pos.y).abs() < 0.001);
        assert!((pos.z - 10.0).abs() < 0.001);
    }

    #[test]
    fn test_camera_orbit() {
        let mut camera = Camera::new();
        let initial_azimuth = camera.azimuth;

        camera.orbit(0.5, 0.0);
        assert!((camera.azimuth - initial_azimuth - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_camera_elevation_clamp() {
        let mut camera = Camera::new();

        // Try to look straight up
        camera.orbit(0.0, 10.0);
        assert!(camera.elevation < std::f32::consts::FRAC_PI_2);

        // Try to look straight down
        camera.orbit(0.0, -20.0);
        assert!(camera.elevation > -std::f32::consts::FRAC_PI_2);
    }

    #[test]
    fn test_camera_zoom() {
        let mut camera = Camera::new();
        let initial_distance = camera.distance;

        camera.zoom(0.5);
        assert!((camera.distance - initial_distance * 0.5).abs() < 0.001);
    }

    #[test]
    fn test_fit_to_bounds() {
        let mut camera = Camera::new();
        let min = Vec3::new(-10.0, -5.0, -10.0);
        let max = Vec3::new(10.0, 5.0, 10.0);

        camera.fit_to_bounds(min, max);

        assert_eq!(camera.target, Vec3::ZERO);
        assert!(camera.distance > 0.0);
    }
}
