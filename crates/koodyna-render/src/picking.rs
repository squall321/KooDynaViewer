//! Object picking and selection system.
//!
//! Provides GPU-based picking for selecting nodes, elements, and parts.

use crate::camera::Camera;
use crate::error::RenderResult;
use crate::gpu::GpuContext;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use std::collections::HashSet;

/// Pickable object type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PickType {
    /// No object picked
    None,
    /// Node picked
    Node(u32),
    /// Element picked
    Element(u32),
    /// Part picked
    Part(u32),
}

impl Default for PickType {
    fn default() -> Self {
        Self::None
    }
}

/// Pick mode for selection behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PickMode {
    /// Pick single object (replace selection)
    #[default]
    Single,
    /// Add to current selection
    Add,
    /// Remove from current selection
    Remove,
    /// Toggle selection state
    Toggle,
    /// Box selection
    Box,
}

/// Selection state for managing selected objects.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    /// Selected node IDs
    pub nodes: HashSet<u32>,
    /// Selected element IDs
    pub elements: HashSet<u32>,
    /// Selected part IDs
    pub parts: HashSet<u32>,
    /// Highlight color for selection
    pub highlight_color: Vec4,
    /// Whether selection is active
    pub active: bool,
}

impl Selection {
    /// Create a new empty selection.
    pub fn new() -> Self {
        Self {
            nodes: HashSet::new(),
            elements: HashSet::new(),
            parts: HashSet::new(),
            highlight_color: Vec4::new(1.0, 0.5, 0.0, 1.0), // Orange
            active: true,
        }
    }

    /// Clear all selections.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.elements.clear();
        self.parts.clear();
    }

    /// Clear only node selections.
    pub fn clear_nodes(&mut self) {
        self.nodes.clear();
    }

    /// Clear only element selections.
    pub fn clear_elements(&mut self) {
        self.elements.clear();
    }

    /// Clear only part selections.
    pub fn clear_parts(&mut self) {
        self.parts.clear();
    }

    /// Select a node.
    pub fn select_node(&mut self, id: u32, mode: PickMode) {
        match mode {
            PickMode::Single => {
                self.nodes.clear();
                self.nodes.insert(id);
            }
            PickMode::Add => {
                self.nodes.insert(id);
            }
            PickMode::Remove => {
                self.nodes.remove(&id);
            }
            PickMode::Toggle => {
                if self.nodes.contains(&id) {
                    self.nodes.remove(&id);
                } else {
                    self.nodes.insert(id);
                }
            }
            PickMode::Box => {
                self.nodes.insert(id);
            }
        }
    }

    /// Select an element.
    pub fn select_element(&mut self, id: u32, mode: PickMode) {
        match mode {
            PickMode::Single => {
                self.elements.clear();
                self.elements.insert(id);
            }
            PickMode::Add => {
                self.elements.insert(id);
            }
            PickMode::Remove => {
                self.elements.remove(&id);
            }
            PickMode::Toggle => {
                if self.elements.contains(&id) {
                    self.elements.remove(&id);
                } else {
                    self.elements.insert(id);
                }
            }
            PickMode::Box => {
                self.elements.insert(id);
            }
        }
    }

    /// Select a part.
    pub fn select_part(&mut self, id: u32, mode: PickMode) {
        match mode {
            PickMode::Single => {
                self.parts.clear();
                self.parts.insert(id);
            }
            PickMode::Add => {
                self.parts.insert(id);
            }
            PickMode::Remove => {
                self.parts.remove(&id);
            }
            PickMode::Toggle => {
                if self.parts.contains(&id) {
                    self.parts.remove(&id);
                } else {
                    self.parts.insert(id);
                }
            }
            PickMode::Box => {
                self.parts.insert(id);
            }
        }
    }

    /// Check if a node is selected.
    pub fn is_node_selected(&self, id: u32) -> bool {
        self.nodes.contains(&id)
    }

    /// Check if an element is selected.
    pub fn is_element_selected(&self, id: u32) -> bool {
        self.elements.contains(&id)
    }

    /// Check if a part is selected.
    pub fn is_part_selected(&self, id: u32) -> bool {
        self.parts.contains(&id)
    }

    /// Get the number of selected nodes.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Get the number of selected elements.
    pub fn element_count(&self) -> usize {
        self.elements.len()
    }

    /// Get the number of selected parts.
    pub fn part_count(&self) -> usize {
        self.parts.len()
    }

    /// Check if selection is empty.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.elements.is_empty() && self.parts.is_empty()
    }

    /// Get total selection count.
    pub fn total_count(&self) -> usize {
        self.nodes.len() + self.elements.len() + self.parts.len()
    }
}

/// Ray for picking calculations.
#[derive(Debug, Clone, Copy)]
pub struct Ray {
    /// Ray origin
    pub origin: Vec3,
    /// Ray direction (normalized)
    pub direction: Vec3,
}

impl Ray {
    /// Create a new ray.
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
        }
    }

    /// Create a ray from screen coordinates and camera.
    pub fn from_screen(screen_pos: Vec2, screen_size: Vec2, camera: &Camera) -> Self {
        // Convert screen coordinates to NDC [-1, 1]
        let ndc_x = (2.0 * screen_pos.x / screen_size.x) - 1.0;
        let ndc_y = 1.0 - (2.0 * screen_pos.y / screen_size.y);

        // Get inverse matrices
        let view = camera.view_matrix();
        let proj = camera.projection_matrix();
        let inv_view_proj = (proj * view).inverse();

        // Create near and far points in NDC
        let near_ndc = Vec4::new(ndc_x, ndc_y, 0.0, 1.0);
        let far_ndc = Vec4::new(ndc_x, ndc_y, 1.0, 1.0);

        // Transform to world space
        let near_world = inv_view_proj * near_ndc;
        let far_world = inv_view_proj * far_ndc;

        let near = near_world.truncate() / near_world.w;
        let far = far_world.truncate() / far_world.w;

        let direction = (far - near).normalize();

        Self {
            origin: near,
            direction,
        }
    }

    /// Get a point along the ray at distance t.
    pub fn at(&self, t: f32) -> Vec3 {
        self.origin + self.direction * t
    }

    /// Test intersection with a triangle.
    /// Returns the distance along the ray if hit, None otherwise.
    pub fn intersect_triangle(&self, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
        // Möller–Trumbore intersection algorithm
        let epsilon = 1e-6;

        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        let h = self.direction.cross(edge2);
        let a = edge1.dot(h);

        if a.abs() < epsilon {
            return None; // Ray parallel to triangle
        }

        let f = 1.0 / a;
        let s = self.origin - v0;
        let u = f * s.dot(h);

        if !(0.0..=1.0).contains(&u) {
            return None;
        }

        let q = s.cross(edge1);
        let v = f * self.direction.dot(q);

        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = f * edge2.dot(q);

        if t > epsilon {
            Some(t)
        } else {
            None
        }
    }

    /// Test intersection with a sphere.
    pub fn intersect_sphere(&self, center: Vec3, radius: f32) -> Option<f32> {
        let oc = self.origin - center;
        let a = self.direction.dot(self.direction);
        let b = 2.0 * oc.dot(self.direction);
        let c = oc.dot(oc) - radius * radius;
        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            None
        } else {
            let t = (-b - discriminant.sqrt()) / (2.0 * a);
            if t > 0.0 {
                Some(t)
            } else {
                None
            }
        }
    }

    /// Test intersection with an axis-aligned bounding box.
    pub fn intersect_aabb(&self, min: Vec3, max: Vec3) -> Option<f32> {
        let inv_dir = Vec3::new(
            1.0 / self.direction.x,
            1.0 / self.direction.y,
            1.0 / self.direction.z,
        );

        let t1 = (min.x - self.origin.x) * inv_dir.x;
        let t2 = (max.x - self.origin.x) * inv_dir.x;
        let t3 = (min.y - self.origin.y) * inv_dir.y;
        let t4 = (max.y - self.origin.y) * inv_dir.y;
        let t5 = (min.z - self.origin.z) * inv_dir.z;
        let t6 = (max.z - self.origin.z) * inv_dir.z;

        let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
        let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

        if tmax < 0.0 || tmin > tmax {
            None
        } else {
            Some(if tmin < 0.0 { tmax } else { tmin })
        }
    }
}

/// Pick result containing hit information.
#[derive(Debug, Clone)]
pub struct PickResult {
    /// Type of object picked
    pub pick_type: PickType,
    /// Distance from camera
    pub distance: f32,
    /// World position of hit point
    pub hit_point: Vec3,
    /// Normal at hit point (if available)
    pub normal: Option<Vec3>,
}

impl Default for PickResult {
    fn default() -> Self {
        Self {
            pick_type: PickType::None,
            distance: f32::MAX,
            hit_point: Vec3::ZERO,
            normal: None,
        }
    }
}

/// Picker for performing pick operations.
#[derive(Debug, Clone)]
pub struct Picker {
    /// Current pick mode
    pub mode: PickMode,
    /// Enable node picking
    pub pick_nodes: bool,
    /// Enable element picking
    pub pick_elements: bool,
    /// Enable part picking
    pub pick_parts: bool,
    /// Node pick radius (in world units)
    pub node_radius: f32,
    /// Box selection start point
    box_start: Option<Vec2>,
    /// Box selection end point
    box_end: Option<Vec2>,
}

impl Default for Picker {
    fn default() -> Self {
        Self {
            mode: PickMode::Single,
            pick_nodes: false,
            pick_elements: true,
            pick_parts: false,
            node_radius: 0.5,
            box_start: None,
            box_end: None,
        }
    }
}

impl Picker {
    /// Create a new picker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set pick mode.
    pub fn set_mode(&mut self, mode: PickMode) {
        self.mode = mode;
    }

    /// Enable/disable node picking.
    pub fn set_pick_nodes(&mut self, enabled: bool) {
        self.pick_nodes = enabled;
    }

    /// Enable/disable element picking.
    pub fn set_pick_elements(&mut self, enabled: bool) {
        self.pick_elements = enabled;
    }

    /// Enable/disable part picking.
    pub fn set_pick_parts(&mut self, enabled: bool) {
        self.pick_parts = enabled;
    }

    /// Start box selection.
    pub fn start_box(&mut self, pos: Vec2) {
        self.box_start = Some(pos);
        self.box_end = Some(pos);
    }

    /// Update box selection.
    pub fn update_box(&mut self, pos: Vec2) {
        self.box_end = Some(pos);
    }

    /// End box selection and get the box bounds.
    pub fn end_box(&mut self) -> Option<(Vec2, Vec2)> {
        let result = match (self.box_start, self.box_end) {
            (Some(start), Some(end)) => {
                let min = Vec2::new(start.x.min(end.x), start.y.min(end.y));
                let max = Vec2::new(start.x.max(end.x), start.y.max(end.y));
                Some((min, max))
            }
            _ => None,
        };

        self.box_start = None;
        self.box_end = None;
        result
    }

    /// Check if box selection is active.
    pub fn is_box_active(&self) -> bool {
        self.box_start.is_some()
    }

    /// Get current box bounds (for rendering).
    pub fn box_bounds(&self) -> Option<(Vec2, Vec2)> {
        match (self.box_start, self.box_end) {
            (Some(start), Some(end)) => {
                let min = Vec2::new(start.x.min(end.x), start.y.min(end.y));
                let max = Vec2::new(start.x.max(end.x), start.y.max(end.y));
                Some((min, max))
            }
            _ => None,
        }
    }
}

/// Picking uniform for GPU-based picking.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct PickingUniform {
    /// View-projection matrix
    pub view_proj: [[f32; 4]; 4],
    /// Screen size (width, height)
    pub screen_size: [f32; 2],
    /// Pick position (x, y)
    pub pick_pos: [f32; 2],
}

impl PickingUniform {
    pub fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            screen_size: [800.0, 600.0],
            pick_pos: [0.0, 0.0],
        }
    }
}

impl Default for PickingUniform {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_operations() {
        let mut sel = Selection::new();

        sel.select_node(1, PickMode::Single);
        assert!(sel.is_node_selected(1));
        assert_eq!(sel.node_count(), 1);

        sel.select_node(2, PickMode::Add);
        assert!(sel.is_node_selected(1));
        assert!(sel.is_node_selected(2));
        assert_eq!(sel.node_count(), 2);

        sel.select_node(1, PickMode::Remove);
        assert!(!sel.is_node_selected(1));
        assert!(sel.is_node_selected(2));

        sel.select_node(2, PickMode::Toggle);
        assert!(!sel.is_node_selected(2));

        sel.select_node(3, PickMode::Toggle);
        assert!(sel.is_node_selected(3));
    }

    #[test]
    fn test_selection_clear() {
        let mut sel = Selection::new();

        sel.select_node(1, PickMode::Add);
        sel.select_element(2, PickMode::Add);
        sel.select_part(3, PickMode::Add);

        assert_eq!(sel.total_count(), 3);

        sel.clear();
        assert!(sel.is_empty());
    }

    #[test]
    fn test_ray_triangle_intersection() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);

        let v0 = Vec3::new(-1.0, -1.0, 0.0);
        let v1 = Vec3::new(1.0, -1.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        let hit = ray.intersect_triangle(v0, v1, v2);
        assert!(hit.is_some());
        assert!((hit.unwrap() - 5.0).abs() < 0.001);
    }

    #[test]
    fn test_ray_triangle_miss() {
        let ray = Ray::new(Vec3::new(5.0, 0.0, -5.0), Vec3::Z);

        let v0 = Vec3::new(-1.0, -1.0, 0.0);
        let v1 = Vec3::new(1.0, -1.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        let hit = ray.intersect_triangle(v0, v1, v2);
        assert!(hit.is_none());
    }

    #[test]
    fn test_ray_sphere_intersection() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        let hit = ray.intersect_sphere(Vec3::ZERO, 1.0);

        assert!(hit.is_some());
        assert!((hit.unwrap() - 4.0).abs() < 0.001);
    }

    #[test]
    fn test_ray_aabb_intersection() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::Z);
        let hit = ray.intersect_aabb(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));

        assert!(hit.is_some());
        assert!((hit.unwrap() - 4.0).abs() < 0.001);
    }

    #[test]
    fn test_picker_box_selection() {
        let mut picker = Picker::new();

        picker.start_box(Vec2::new(10.0, 10.0));
        picker.update_box(Vec2::new(100.0, 100.0));

        assert!(picker.is_box_active());

        let bounds = picker.end_box();
        assert!(bounds.is_some());

        let (min, max) = bounds.unwrap();
        assert_eq!(min, Vec2::new(10.0, 10.0));
        assert_eq!(max, Vec2::new(100.0, 100.0));

        assert!(!picker.is_box_active());
    }
}
