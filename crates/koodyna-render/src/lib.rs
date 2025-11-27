//! # koodyna-render
//!
//! High-performance rendering engine for KooDynaViewer using wgpu.
//!
//! This crate provides:
//! - GPU-accelerated mesh rendering with Phong lighting
//! - Contour visualization for scalar results (stress, strain, displacement)
//! - Section plane cutting for internal visualization
//! - Animation playback for time-dependent results
//! - Orbital camera controls with standard views
//! - Support for multiple element types (Shell3/4, Solid4/6/8, ThickShell8)
//!
//! ## Supported Backends
//!
//! - Vulkan (Linux, Windows)
//! - Metal (macOS)
//! - DX12 (Windows)
//! - WebGPU (Browser)
//!
//! ## Basic Usage
//!
//! ```ignore
//! use koodyna_render::{GpuContext, MeshRenderer, Camera};
//!
//! // Initialize GPU
//! let gpu = GpuContext::new().await?;
//!
//! // Create renderer
//! let mut renderer = MeshRenderer::new(&gpu, surface_format)?;
//!
//! // Load mesh
//! renderer.load_mesh(&gpu, &parsed_mesh);
//!
//! // Set up camera
//! let mut camera = Camera::new();
//! if let Some((min, max)) = renderer.bounds() {
//!     camera.fit_to_bounds(min, max);
//! }
//!
//! // Render
//! renderer.update_camera(&gpu, &camera);
//! renderer.render(&gpu, &surface, &output)?;
//! ```
//!
//! ## Contour Visualization
//!
//! ```ignore
//! use koodyna_render::{ColorMap, ColorMapType, ContourSettings, ContourType};
//!
//! let mut settings = ContourSettings::default();
//! settings.contour_type = ContourType::StressVonMises;
//! settings.color_map = ColorMap::new(ColorMapType::Rainbow)
//!     .with_range(0.0, 1000.0)
//!     .with_levels(10);
//! ```
//!
//! ## Section Plane
//!
//! ```ignore
//! use koodyna_render::{SectionPlane, SectionAxis};
//!
//! let mut section = SectionPlane::x_axis(0.0);
//! section.enable();
//! section.show_cap = true;
//! ```
//!
//! ## Animation
//!
//! ```ignore
//! use koodyna_render::{AnimationController, LoopMode};
//!
//! let mut anim = AnimationController::new();
//! anim.setup(100, Some(frame_times));
//! anim.set_loop_mode(LoopMode::Loop);
//! anim.play();
//!
//! // In render loop
//! if anim.update() {
//!     let frame = anim.current_frame();
//!     // Update mesh with new state data
//! }
//! ```

// Core modules
pub mod animation;
pub mod camera;
pub mod colormap;
pub mod contour;
pub mod error;
pub mod export;
pub mod gpu;
pub mod mesh_renderer;
pub mod picking;
pub mod pipeline;
pub mod section;
pub mod smooth;
pub mod types;
pub mod visibility;

// Re-exports - Animation
pub use animation::{AnimationController, AnimationEvent, FrameInfo, LoopMode, PlaybackState};

// Re-exports - Camera
pub use camera::{Camera, CameraController};

// Re-exports - Color Map
pub use colormap::{ColorMap, ColorMapType, ContourSettings, ContourType};

// Re-exports - Contour
pub use contour::{ContourMesh, ContourPipeline, ContourUniform, ContourVertex};

// Re-exports - Error
pub use error::{RenderError, RenderResult};

// Re-exports - GPU
pub use gpu::{GpuContext, RenderSurface};

// Re-exports - Mesh Renderer
pub use mesh_renderer::MeshRenderer;

// Re-exports - Pipeline
pub use pipeline::{GpuMesh, MeshPipeline};

// Re-exports - Section
pub use section::{SectionAxis, SectionController, SectionPlane, SectionUniform};

// Re-exports - Types
pub use types::{CameraUniform, LightUniform, RenderSettings, Vertex};

// Re-exports - Picking
pub use picking::{PickMode, PickResult, PickType, Picker, PickingUniform, Ray, Selection};

// Re-exports - Visibility
pub use visibility::{
    PartVisibility, VisibilityFilter, VisibilityManager, VisibilityState, VisibilityStats,
};

// Re-exports - Export
pub use export::{DataFormat, Exporter, ImageFormat, ScreenshotSettings};

// Re-exports - Smooth Contour
pub use smooth::{
    calculate_smooth_normals, compute_smooth_contour_data, element_to_node_averaging,
    element_to_node_averaging_weighted, NodeAveragedData, SmoothContourConfig, WeightMode,
};
