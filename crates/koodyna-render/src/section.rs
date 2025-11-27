//! Section plane functionality for cutting visualization.
//!
//! Provides section plane cutting to view internal structures of the model.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};

/// Section plane axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SectionAxis {
    /// X axis (YZ plane)
    #[default]
    X,
    /// Y axis (XZ plane)
    Y,
    /// Z axis (XY plane)
    Z,
    /// Custom normal
    Custom,
}

/// Section plane definition.
#[derive(Debug, Clone)]
pub struct SectionPlane {
    /// Plane normal (normalized)
    pub normal: Vec3,
    /// Point on the plane
    pub point: Vec3,
    /// Is the section plane enabled
    pub enabled: bool,
    /// Show the cut cap surface
    pub show_cap: bool,
    /// Flip the clipping direction
    pub flip: bool,
    /// Cap color
    pub cap_color: Vec4,
}

impl Default for SectionPlane {
    fn default() -> Self {
        Self {
            normal: Vec3::X,
            point: Vec3::ZERO,
            enabled: false,
            show_cap: true,
            flip: false,
            cap_color: Vec4::new(0.8, 0.8, 0.8, 1.0),
        }
    }
}

impl SectionPlane {
    /// Create a new section plane with the given normal and point.
    pub fn new(normal: Vec3, point: Vec3) -> Self {
        Self {
            normal: normal.normalize(),
            point,
            ..Default::default()
        }
    }

    /// Create a section plane aligned with the X axis (YZ cutting plane).
    pub fn x_axis(position: f32) -> Self {
        Self {
            normal: Vec3::X,
            point: Vec3::new(position, 0.0, 0.0),
            enabled: true,
            ..Default::default()
        }
    }

    /// Create a section plane aligned with the Y axis (XZ cutting plane).
    pub fn y_axis(position: f32) -> Self {
        Self {
            normal: Vec3::Y,
            point: Vec3::new(0.0, position, 0.0),
            enabled: true,
            ..Default::default()
        }
    }

    /// Create a section plane aligned with the Z axis (XY cutting plane).
    pub fn z_axis(position: f32) -> Self {
        Self {
            normal: Vec3::Z,
            point: Vec3::new(0.0, 0.0, position),
            enabled: true,
            ..Default::default()
        }
    }

    /// Set the plane from axis and position.
    pub fn set_axis(&mut self, axis: SectionAxis, position: f32) {
        match axis {
            SectionAxis::X => {
                self.normal = Vec3::X;
                self.point = Vec3::new(position, 0.0, 0.0);
            }
            SectionAxis::Y => {
                self.normal = Vec3::Y;
                self.point = Vec3::new(0.0, position, 0.0);
            }
            SectionAxis::Z => {
                self.normal = Vec3::Z;
                self.point = Vec3::new(0.0, 0.0, position);
            }
            SectionAxis::Custom => {
                // Keep current normal, just update point along normal
                self.point = self.normal * position;
            }
        }
    }

    /// Get the plane equation coefficients (ax + by + cz + d = 0).
    pub fn plane_equation(&self) -> Vec4 {
        // d = -dot(normal, point)
        let d = -self.normal.dot(self.point);
        Vec4::new(self.normal.x, self.normal.y, self.normal.z, d)
    }

    /// Calculate signed distance from a point to the plane.
    pub fn signed_distance(&self, point: Vec3) -> f32 {
        self.normal.dot(point - self.point)
    }

    /// Check if a point is on the visible side of the plane.
    pub fn is_visible(&self, point: Vec3) -> bool {
        if !self.enabled {
            return true;
        }
        let dist = self.signed_distance(point);
        if self.flip {
            dist <= 0.0
        } else {
            dist >= 0.0
        }
    }

    /// Get the transformation matrix to align with the section plane.
    pub fn plane_transform(&self) -> Mat4 {
        // Create rotation to align Z axis with plane normal
        let up = if self.normal.y.abs() > 0.9 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let right = up.cross(self.normal).normalize();
        let corrected_up = self.normal.cross(right);

        Mat4::from_cols(
            right.extend(0.0),
            corrected_up.extend(0.0),
            self.normal.extend(0.0),
            self.point.extend(1.0),
        )
    }

    /// Toggle the section plane enabled state.
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    /// Enable the section plane.
    pub fn enable(&mut self) {
        self.enabled = true;
    }

    /// Disable the section plane.
    pub fn disable(&mut self) {
        self.enabled = false;
    }
}

/// Section plane uniform data sent to GPU.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SectionUniform {
    /// Plane equation (xyz = normal, w = distance)
    pub plane: [f32; 4],
    /// Cap color
    pub cap_color: [f32; 4],
    /// Flags: bit 0 = enabled, bit 1 = show_cap, bit 2 = flip
    pub flags: u32,
    pub _padding: [u32; 3],
}

impl SectionUniform {
    pub fn new() -> Self {
        Self {
            plane: [1.0, 0.0, 0.0, 0.0],
            cap_color: [0.8, 0.8, 0.8, 1.0],
            flags: 0,
            _padding: [0; 3],
        }
    }

    pub fn from_section_plane(section: &SectionPlane) -> Self {
        let plane_eq = section.plane_equation();

        let mut flags = 0u32;
        if section.enabled {
            flags |= 1;
        }
        if section.show_cap {
            flags |= 2;
        }
        if section.flip {
            flags |= 4;
        }

        Self {
            plane: plane_eq.to_array(),
            cap_color: section.cap_color.to_array(),
            flags,
            _padding: [0; 3],
        }
    }
}

impl Default for SectionUniform {
    fn default() -> Self {
        Self::new()
    }
}

/// Section plane controller for interactive manipulation.
#[derive(Debug, Clone)]
pub struct SectionController {
    /// Drag sensitivity
    pub sensitivity: f32,
    /// Current axis
    pub axis: SectionAxis,
    /// Minimum position
    pub min_position: f32,
    /// Maximum position
    pub max_position: f32,
    /// Current position along the axis
    pub position: f32,
}

impl Default for SectionController {
    fn default() -> Self {
        Self {
            sensitivity: 0.01,
            axis: SectionAxis::X,
            min_position: -1000.0,
            max_position: 1000.0,
            position: 0.0,
        }
    }
}

impl SectionController {
    /// Create a new section controller.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set bounds based on model bounding box.
    pub fn set_bounds(&mut self, min: Vec3, max: Vec3) {
        let center = (min + max) * 0.5;
        let half_size = (max - min) * 0.5;

        match self.axis {
            SectionAxis::X => {
                self.min_position = min.x;
                self.max_position = max.x;
                self.position = center.x;
            }
            SectionAxis::Y => {
                self.min_position = min.y;
                self.max_position = max.y;
                self.position = center.y;
            }
            SectionAxis::Z => {
                self.min_position = min.z;
                self.max_position = max.z;
                self.position = center.z;
            }
            SectionAxis::Custom => {
                let max_half = half_size.x.max(half_size.y).max(half_size.z);
                self.min_position = -max_half;
                self.max_position = max_half;
                self.position = 0.0;
            }
        }
    }

    /// Change the section axis.
    pub fn set_axis(&mut self, axis: SectionAxis, min: Vec3, max: Vec3) {
        self.axis = axis;
        self.set_bounds(min, max);
    }

    /// Process drag input to move the section plane.
    pub fn process_drag(&mut self, delta: f32) {
        self.position += delta * self.sensitivity * (self.max_position - self.min_position);
        self.position = self.position.clamp(self.min_position, self.max_position);
    }

    /// Set position as a normalized value [0, 1].
    pub fn set_normalized_position(&mut self, t: f32) {
        self.position = self.min_position + t * (self.max_position - self.min_position);
    }

    /// Get position as a normalized value [0, 1].
    pub fn normalized_position(&self) -> f32 {
        if (self.max_position - self.min_position).abs() < f32::EPSILON {
            0.5
        } else {
            (self.position - self.min_position) / (self.max_position - self.min_position)
        }
    }

    /// Apply current controller state to a section plane.
    pub fn apply_to(&self, section: &mut SectionPlane) {
        section.set_axis(self.axis, self.position);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_section_plane_default() {
        let plane = SectionPlane::default();
        assert_eq!(plane.normal, Vec3::X);
        assert_eq!(plane.point, Vec3::ZERO);
        assert!(!plane.enabled);
    }

    #[test]
    fn test_section_plane_x_axis() {
        let plane = SectionPlane::x_axis(5.0);
        assert_eq!(plane.normal, Vec3::X);
        assert_eq!(plane.point.x, 5.0);
        assert!(plane.enabled);
    }

    #[test]
    fn test_plane_equation() {
        let plane = SectionPlane::x_axis(3.0);
        let eq = plane.plane_equation();

        // x + 0*y + 0*z - 3 = 0
        assert_eq!(eq.x, 1.0);
        assert_eq!(eq.y, 0.0);
        assert_eq!(eq.z, 0.0);
        assert_eq!(eq.w, -3.0);
    }

    #[test]
    fn test_signed_distance() {
        let plane = SectionPlane::x_axis(0.0);

        // Point at x=5 should be 5 units away
        let dist = plane.signed_distance(Vec3::new(5.0, 0.0, 0.0));
        assert!((dist - 5.0).abs() < 0.001);

        // Point at x=-3 should be -3 units away
        let dist = plane.signed_distance(Vec3::new(-3.0, 0.0, 0.0));
        assert!((dist - (-3.0)).abs() < 0.001);
    }

    #[test]
    fn test_is_visible() {
        let mut plane = SectionPlane::x_axis(0.0);
        plane.enabled = true;

        // Positive x should be visible
        assert!(plane.is_visible(Vec3::new(1.0, 0.0, 0.0)));

        // Negative x should not be visible
        assert!(!plane.is_visible(Vec3::new(-1.0, 0.0, 0.0)));

        // With flip, negative x should be visible
        plane.flip = true;
        assert!(!plane.is_visible(Vec3::new(1.0, 0.0, 0.0)));
        assert!(plane.is_visible(Vec3::new(-1.0, 0.0, 0.0)));
    }

    #[test]
    fn test_section_uniform_flags() {
        let mut plane = SectionPlane::default();
        plane.enabled = true;
        plane.show_cap = true;
        plane.flip = true;

        let uniform = SectionUniform::from_section_plane(&plane);

        assert_eq!(uniform.flags & 1, 1); // enabled
        assert_eq!(uniform.flags & 2, 2); // show_cap
        assert_eq!(uniform.flags & 4, 4); // flip
    }

    #[test]
    fn test_section_controller_bounds() {
        let mut controller = SectionController::new();
        controller.axis = SectionAxis::X;
        controller.set_bounds(Vec3::new(-10.0, -5.0, -8.0), Vec3::new(10.0, 5.0, 8.0));

        assert_eq!(controller.min_position, -10.0);
        assert_eq!(controller.max_position, 10.0);
        assert_eq!(controller.position, 0.0); // center
    }

    #[test]
    fn test_normalized_position() {
        let mut controller = SectionController::new();
        controller.min_position = 0.0;
        controller.max_position = 100.0;

        controller.set_normalized_position(0.5);
        assert!((controller.position - 50.0).abs() < 0.001);

        assert!((controller.normalized_position() - 0.5).abs() < 0.001);
    }
}
