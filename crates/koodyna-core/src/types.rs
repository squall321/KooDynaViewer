//! Common type definitions used across the project

use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Node ID type (1-indexed as per LS-DYNA convention)
pub type NodeId = u32;

/// Element ID type (1-indexed as per LS-DYNA convention)
pub type ElementId = u32;

/// Part ID type (1-indexed as per LS-DYNA convention)
pub type PartId = u32;

/// Material ID type
pub type MaterialId = u32;

/// State/Frame index (0-indexed)
pub type StateIndex = usize;

/// 3D position (x, y, z)
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable, Serialize, Deserialize)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Position {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn to_vec3(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    pub fn from_vec3(v: Vec3) -> Self {
        Self {
            x: v.x,
            y: v.y,
            z: v.z,
        }
    }
}

impl From<[f32; 3]> for Position {
    fn from(arr: [f32; 3]) -> Self {
        Self {
            x: arr[0],
            y: arr[1],
            z: arr[2],
        }
    }
}

impl From<Position> for [f32; 3] {
    fn from(p: Position) -> Self {
        [p.x, p.y, p.z]
    }
}

/// Bounding box for spatial queries
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min: Position,
    pub max: Position,
}

impl BoundingBox {
    pub fn new(min: Position, max: Position) -> Self {
        Self { min, max }
    }

    /// Create from a collection of positions
    pub fn from_positions(positions: impl IntoIterator<Item = Position>) -> Option<Self> {
        let mut iter = positions.into_iter();
        let first = iter.next()?;

        let mut min = first;
        let mut max = first;

        for pos in iter {
            min.x = min.x.min(pos.x);
            min.y = min.y.min(pos.y);
            min.z = min.z.min(pos.z);
            max.x = max.x.max(pos.x);
            max.y = max.y.max(pos.y);
            max.z = max.z.max(pos.z);
        }

        Some(Self { min, max })
    }

    /// Get the center of the bounding box
    pub fn center(&self) -> Position {
        Position {
            x: (self.min.x + self.max.x) * 0.5,
            y: (self.min.y + self.max.y) * 0.5,
            z: (self.min.z + self.max.z) * 0.5,
        }
    }

    /// Get the size (extent) of the bounding box
    pub fn size(&self) -> Position {
        Position {
            x: self.max.x - self.min.x,
            y: self.max.y - self.min.y,
            z: self.max.z - self.min.z,
        }
    }

    /// Get the diagonal length
    pub fn diagonal(&self) -> f32 {
        let size = self.size();
        (size.x * size.x + size.y * size.y + size.z * size.z).sqrt()
    }

    /// Check if a point is inside the bounding box
    pub fn contains(&self, point: Position) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    /// Expand the bounding box to include another box
    pub fn expand(&mut self, other: &BoundingBox) {
        self.min.x = self.min.x.min(other.min.x);
        self.min.y = self.min.y.min(other.min.y);
        self.min.z = self.min.z.min(other.min.z);
        self.max.x = self.max.x.max(other.max.x);
        self.max.y = self.max.y.max(other.max.y);
        self.max.z = self.max.z.max(other.max.z);
    }
}

/// Color in RGBA format
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, Pod, Zeroable, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    pub const RED: Self = Self {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    pub const GREEN: Self = Self {
        r: 0.0,
        g: 1.0,
        b: 0.0,
        a: 1.0,
    };
    pub const BLUE: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 1.0,
        a: 1.0,
    };

    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Create from u8 values (0-255)
    pub fn from_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_conversions() {
        let pos = Position::new(1.0, 2.0, 3.0);
        let arr: [f32; 3] = pos.into();
        assert_eq!(arr, [1.0, 2.0, 3.0]);

        let pos2 = Position::from([4.0, 5.0, 6.0]);
        assert_eq!(pos2.x, 4.0);
    }

    #[test]
    fn test_bounding_box() {
        let positions = vec![
            Position::new(0.0, 0.0, 0.0),
            Position::new(1.0, 2.0, 3.0),
            Position::new(-1.0, -2.0, -3.0),
        ];

        let bbox = BoundingBox::from_positions(positions).unwrap();
        assert_eq!(bbox.min.x, -1.0);
        assert_eq!(bbox.max.z, 3.0);
        assert!(bbox.contains(Position::new(0.0, 0.0, 0.0)));
        assert!(!bbox.contains(Position::new(10.0, 0.0, 0.0)));
    }
}
