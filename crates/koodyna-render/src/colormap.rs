//! Color maps for contour visualization.
//!
//! Provides various color maps for mapping scalar values to colors,
//! commonly used in FEA post-processing for stress, strain, displacement visualization.

use glam::Vec4;

/// Color map type enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ColorMapType {
    /// Rainbow (red to violet)
    #[default]
    Rainbow,
    /// Jet (blue to red through cyan, green, yellow)
    Jet,
    /// Hot (black to white through red, yellow)
    Hot,
    /// Cool (cyan to magenta)
    Cool,
    /// Viridis (perceptually uniform, colorblind friendly)
    Viridis,
    /// Plasma (perceptually uniform)
    Plasma,
    /// Blue to Red (diverging)
    BlueRed,
    /// Grayscale
    Grayscale,
}

/// Color map for scalar to color conversion.
#[derive(Debug, Clone)]
pub struct ColorMap {
    /// Color map type
    pub map_type: ColorMapType,
    /// Minimum value
    pub min_value: f32,
    /// Maximum value
    pub max_value: f32,
    /// Number of discrete levels (0 for continuous)
    pub num_levels: u32,
    /// Reverse the color map
    pub reversed: bool,
}

impl Default for ColorMap {
    fn default() -> Self {
        Self {
            map_type: ColorMapType::Rainbow,
            min_value: 0.0,
            max_value: 1.0,
            num_levels: 0,
            reversed: false,
        }
    }
}

impl ColorMap {
    /// Create a new color map with the given type.
    pub fn new(map_type: ColorMapType) -> Self {
        Self {
            map_type,
            ..Default::default()
        }
    }

    /// Set the value range.
    pub fn with_range(mut self, min: f32, max: f32) -> Self {
        self.min_value = min;
        self.max_value = max;
        self
    }

    /// Set the number of discrete levels.
    pub fn with_levels(mut self, levels: u32) -> Self {
        self.num_levels = levels;
        self
    }

    /// Reverse the color map.
    pub fn reversed(mut self) -> Self {
        self.reversed = true;
        self
    }

    /// Map a scalar value to a color.
    pub fn map(&self, value: f32) -> Vec4 {
        // Normalize to [0, 1]
        let range = self.max_value - self.min_value;
        let mut t = if range.abs() > f32::EPSILON {
            (value - self.min_value) / range
        } else {
            0.5
        };

        // Clamp to [0, 1]
        t = t.clamp(0.0, 1.0);

        // Apply discrete levels if specified
        if self.num_levels > 0 {
            let step = 1.0 / self.num_levels as f32;
            t = (t / step).floor() * step + step * 0.5;
            t = t.clamp(0.0, 1.0);
        }

        // Reverse if needed
        if self.reversed {
            t = 1.0 - t;
        }

        // Apply color map
        match self.map_type {
            ColorMapType::Rainbow => Self::rainbow(t),
            ColorMapType::Jet => Self::jet(t),
            ColorMapType::Hot => Self::hot(t),
            ColorMapType::Cool => Self::cool(t),
            ColorMapType::Viridis => Self::viridis(t),
            ColorMapType::Plasma => Self::plasma(t),
            ColorMapType::BlueRed => Self::blue_red(t),
            ColorMapType::Grayscale => Self::grayscale(t),
        }
    }

    /// Generate color map texture data (for GPU usage).
    pub fn generate_texture_data(&self, width: u32) -> Vec<u8> {
        let mut data = Vec::with_capacity((width * 4) as usize);
        for i in 0..width {
            let t = i as f32 / (width - 1) as f32;
            let value = self.min_value + t * (self.max_value - self.min_value);
            let color = self.map(value);
            data.push((color.x * 255.0) as u8);
            data.push((color.y * 255.0) as u8);
            data.push((color.z * 255.0) as u8);
            data.push((color.w * 255.0) as u8);
        }
        data
    }

    // Rainbow color map (HSV-based)
    fn rainbow(t: f32) -> Vec4 {
        let h = (1.0 - t) * 270.0; // Red (0) to Violet (270)
        Self::hsv_to_rgb(h, 1.0, 1.0)
    }

    // Jet color map
    fn jet(t: f32) -> Vec4 {
        let r = (1.5 - (4.0 * t - 3.0).abs()).clamp(0.0, 1.0);
        let g = (1.5 - (4.0 * t - 2.0).abs()).clamp(0.0, 1.0);
        let b = (1.5 - (4.0 * t - 1.0).abs()).clamp(0.0, 1.0);
        Vec4::new(r, g, b, 1.0)
    }

    // Hot color map (black -> red -> yellow -> white)
    fn hot(t: f32) -> Vec4 {
        let r = (3.0 * t).clamp(0.0, 1.0);
        let g = (3.0 * t - 1.0).clamp(0.0, 1.0);
        let b = (3.0 * t - 2.0).clamp(0.0, 1.0);
        Vec4::new(r, g, b, 1.0)
    }

    // Cool color map (cyan -> magenta)
    fn cool(t: f32) -> Vec4 {
        Vec4::new(t, 1.0 - t, 1.0, 1.0)
    }

    // Viridis color map (approximation)
    fn viridis(t: f32) -> Vec4 {
        // Simplified viridis approximation
        let r = 0.267004 + t * (0.282327 + t * (-0.101782 + t * 0.511017));
        let g = 0.004874 + t * (0.873473 + t * (0.220198 + t * -0.09868));
        let b = 0.329415 + t * (0.225836 + t * (-0.75727 + t * 0.202212));
        Vec4::new(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0), 1.0)
    }

    // Plasma color map (approximation)
    fn plasma(t: f32) -> Vec4 {
        // Simplified plasma approximation
        let r = 0.050383 + t * (1.861254 + t * (-1.392741 + t * 0.481123));
        let g = 0.029803 + t * (0.155995 + t * (1.370808 + t * -0.556651));
        let b = 0.529607 + t * (0.747714 + t * (-2.279115 + t * 1.001884));
        Vec4::new(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0), 1.0)
    }

    // Blue to Red (diverging)
    fn blue_red(t: f32) -> Vec4 {
        if t < 0.5 {
            let s = t * 2.0;
            Vec4::new(s, s, 1.0, 1.0)
        } else {
            let s = (t - 0.5) * 2.0;
            Vec4::new(1.0, 1.0 - s, 1.0 - s, 1.0)
        }
    }

    // Grayscale
    fn grayscale(t: f32) -> Vec4 {
        Vec4::new(t, t, t, 1.0)
    }

    // HSV to RGB conversion
    fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Vec4 {
        let h = h % 360.0;
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r, g, b) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        Vec4::new(r + m, g + m, b + m, 1.0)
    }
}

/// Contour result type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContourType {
    /// No contour (solid color by part)
    #[default]
    None,
    /// Node displacement magnitude
    DisplacementMagnitude,
    /// Node displacement X component
    DisplacementX,
    /// Node displacement Y component
    DisplacementY,
    /// Node displacement Z component
    DisplacementZ,
    /// Node velocity magnitude
    VelocityMagnitude,
    /// Node acceleration magnitude
    AccelerationMagnitude,
    /// Element stress (von Mises)
    StressVonMises,
    /// Element stress XX
    StressXX,
    /// Element stress YY
    StressYY,
    /// Element stress ZZ
    StressZZ,
    /// Element stress XY
    StressXY,
    /// Element stress YZ
    StressYZ,
    /// Element stress XZ
    StressXZ,
    /// Element plastic strain
    PlasticStrain,
    /// Element effective strain
    EffectiveStrain,
}

impl ContourType {
    /// Get display name for the contour type.
    pub fn display_name(&self) -> &'static str {
        match self {
            ContourType::None => "None",
            ContourType::DisplacementMagnitude => "Displacement Magnitude",
            ContourType::DisplacementX => "Displacement X",
            ContourType::DisplacementY => "Displacement Y",
            ContourType::DisplacementZ => "Displacement Z",
            ContourType::VelocityMagnitude => "Velocity Magnitude",
            ContourType::AccelerationMagnitude => "Acceleration Magnitude",
            ContourType::StressVonMises => "von Mises Stress",
            ContourType::StressXX => "Stress XX",
            ContourType::StressYY => "Stress YY",
            ContourType::StressZZ => "Stress ZZ",
            ContourType::StressXY => "Stress XY",
            ContourType::StressYZ => "Stress YZ",
            ContourType::StressXZ => "Stress XZ",
            ContourType::PlasticStrain => "Plastic Strain",
            ContourType::EffectiveStrain => "Effective Strain",
        }
    }

    /// Check if this is a nodal result.
    pub fn is_nodal(&self) -> bool {
        matches!(
            self,
            ContourType::DisplacementMagnitude
                | ContourType::DisplacementX
                | ContourType::DisplacementY
                | ContourType::DisplacementZ
                | ContourType::VelocityMagnitude
                | ContourType::AccelerationMagnitude
        )
    }

    /// Check if this is an element result.
    pub fn is_elemental(&self) -> bool {
        matches!(
            self,
            ContourType::StressVonMises
                | ContourType::StressXX
                | ContourType::StressYY
                | ContourType::StressZZ
                | ContourType::StressXY
                | ContourType::StressYZ
                | ContourType::StressXZ
                | ContourType::PlasticStrain
                | ContourType::EffectiveStrain
        )
    }
}

/// Contour settings.
#[derive(Debug, Clone)]
pub struct ContourSettings {
    /// Contour type
    pub contour_type: ContourType,
    /// Color map
    pub color_map: ColorMap,
    /// Auto-range based on data
    pub auto_range: bool,
    /// Show legend
    pub show_legend: bool,
}

impl Default for ContourSettings {
    fn default() -> Self {
        Self {
            contour_type: ContourType::None,
            color_map: ColorMap::new(ColorMapType::Rainbow),
            auto_range: true,
            show_legend: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_map_range() {
        let map = ColorMap::new(ColorMapType::Rainbow).with_range(0.0, 100.0);

        // Test boundary values
        let color_min = map.map(0.0);
        let color_max = map.map(100.0);
        let color_mid = map.map(50.0);

        // All colors should be valid (alpha = 1.0)
        assert_eq!(color_min.w, 1.0);
        assert_eq!(color_max.w, 1.0);
        assert_eq!(color_mid.w, 1.0);
    }

    #[test]
    fn test_color_map_clamp() {
        let map = ColorMap::new(ColorMapType::Jet).with_range(0.0, 1.0);

        // Values outside range should be clamped
        let color_below = map.map(-1.0);
        let color_above = map.map(2.0);
        let color_at_min = map.map(0.0);
        let color_at_max = map.map(1.0);

        // Should match boundary values
        assert_eq!(color_below, color_at_min);
        assert_eq!(color_above, color_at_max);
    }

    #[test]
    fn test_discrete_levels() {
        let map = ColorMap::new(ColorMapType::Grayscale)
            .with_range(0.0, 1.0)
            .with_levels(5);

        // With 5 levels, values in same bin should give same color
        let c1 = map.map(0.05);
        let c2 = map.map(0.15);

        // Both should be in the first bin
        assert!((c1.x - c2.x).abs() < 0.01);
    }

    #[test]
    fn test_reversed() {
        let map_normal = ColorMap::new(ColorMapType::Grayscale).with_range(0.0, 1.0);
        let map_reversed = ColorMap::new(ColorMapType::Grayscale).with_range(0.0, 1.0).reversed();

        let normal_at_0 = map_normal.map(0.0);
        let reversed_at_0 = map_reversed.map(0.0);
        let normal_at_1 = map_normal.map(1.0);

        // Reversed at 0 should equal normal at 1
        assert!((reversed_at_0.x - normal_at_1.x).abs() < 0.01);
    }

    #[test]
    fn test_texture_generation() {
        let map = ColorMap::new(ColorMapType::Rainbow).with_range(0.0, 1.0);
        let texture = map.generate_texture_data(256);

        // Should have 256 * 4 bytes (RGBA)
        assert_eq!(texture.len(), 256 * 4);
    }

    #[test]
    fn test_contour_type_classification() {
        assert!(ContourType::DisplacementMagnitude.is_nodal());
        assert!(!ContourType::DisplacementMagnitude.is_elemental());

        assert!(ContourType::StressVonMises.is_elemental());
        assert!(!ContourType::StressVonMises.is_nodal());

        assert!(!ContourType::None.is_nodal());
        assert!(!ContourType::None.is_elemental());
    }
}
