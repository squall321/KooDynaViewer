// Smooth Contour Rendering Shader for KooDynaViewer
//
// This shader provides smooth interpolation of scalar values across element
// boundaries by using per-vertex scalar values that have been averaged at
// shared nodes.
//
// Key features:
// - Smooth gradient interpolation across triangles
// - Anti-aliased isolines using screen-space derivatives
// - Optional band-based discretization
// - Phong shading with smooth normals

// ============================================================================
// Uniforms
// ============================================================================

struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

struct LightUniform {
    direction: vec4<f32>,
    ambient: vec4<f32>,
    diffuse: vec4<f32>,
    specular: vec4<f32>,
};

@group(0) @binding(1)
var<uniform> light: LightUniform;

struct ContourUniform {
    min_value: f32,
    max_value: f32,
    num_levels: u32,
    flags: u32, // bit 0: reversed, bit 1: show_lighting, bit 2: show_isolines, bit 3: aa_isolines
};

@group(0) @binding(2)
var<uniform> contour: ContourUniform;

@group(0) @binding(3)
var color_map_texture: texture_1d<f32>;

@group(0) @binding(4)
var color_map_sampler: sampler;

// ============================================================================
// Vertex Shader
// ============================================================================

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) scalar: f32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) scalar: f32,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.world_position = in.position;
    out.world_normal = normalize(in.normal);
    // Scalar is passed through and will be smoothly interpolated
    out.scalar = in.scalar;

    return out;
}

// ============================================================================
// Helper Functions
// ============================================================================

// Normalize scalar value to [0, 1] range
fn normalize_scalar(value: f32) -> f32 {
    let range = contour.max_value - contour.min_value;
    if (abs(range) < 1e-7) {
        return 0.5;
    }

    var t = (value - contour.min_value) / range;
    t = clamp(t, 0.0, 1.0);

    // Reverse if flag is set
    if ((contour.flags & 1u) != 0u) {
        t = 1.0 - t;
    }

    return t;
}

// Discretize to bands (optional)
fn discretize_to_bands(t: f32) -> f32 {
    if (contour.num_levels == 0u) {
        return t;
    }

    let step = 1.0 / f32(contour.num_levels);
    // Floor to get band index, then center within band
    let band = floor(t / step);
    return clamp(band * step + step * 0.5, 0.0, 1.0);
}

// Compute anti-aliased isoline
// Returns intensity of isoline (0 = no line, 1 = full line)
fn compute_aa_isoline(scalar: f32, num_levels: u32) -> f32 {
    if (num_levels == 0u) {
        return 0.0;
    }

    let t = normalize_scalar(scalar);
    let step = 1.0 / f32(num_levels);

    // Use screen-space derivatives for anti-aliasing
    let dt_dx = dpdx(t);
    let dt_dy = dpdy(t);
    let gradient_length = sqrt(dt_dx * dt_dx + dt_dy * dt_dy);

    // Width of isoline in parameter space (adaptive to screen resolution)
    let line_width = gradient_length * 1.5;

    // Distance to nearest isoline
    let scaled_t = t / step;
    let frac = fract(scaled_t);
    let dist = min(frac, 1.0 - frac) * step;

    // Smooth transition using smoothstep
    if (line_width > 0.0) {
        return 1.0 - smoothstep(0.0, line_width, dist);
    } else {
        // Fallback for degenerate case
        return select(0.0, 1.0, dist < 0.002);
    }
}

// Compute simple (non-AA) isoline
fn compute_simple_isoline(scalar: f32, num_levels: u32) -> f32 {
    if (num_levels == 0u) {
        return 0.0;
    }

    let t = normalize_scalar(scalar);
    let step = 1.0 / f32(num_levels);
    let frac = fract(t / step);

    let line_width = 0.03;
    if (frac < line_width || frac > (1.0 - line_width)) {
        return 1.0;
    }
    return 0.0;
}

// Apply Phong lighting
fn apply_lighting(base_color: vec3<f32>, normal: vec3<f32>, world_pos: vec3<f32>) -> vec3<f32> {
    let n = normalize(normal);
    let light_dir = normalize(light.direction.xyz);
    let view_dir = normalize(camera.camera_pos.xyz - world_pos);

    // Ambient
    let ambient = light.ambient.rgb * base_color;

    // Diffuse (two-sided)
    let ndotl = dot(n, light_dir);
    let diff = max(abs(ndotl), 0.0);
    let diffuse = light.diffuse.rgb * diff * base_color;

    // Specular (Blinn-Phong)
    let halfway = normalize(light_dir + view_dir);
    let ndoth = max(abs(dot(n, halfway)), 0.0);
    let spec = pow(ndoth, 64.0);
    let specular = light.specular.rgb * spec * 0.2;

    return ambient + diffuse + specular;
}

// ============================================================================
// Fragment Shaders
// ============================================================================

// Main fragment shader: Smooth contour with lighting
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Get normalized scalar (smoothly interpolated from vertices)
    let t = normalize_scalar(in.scalar);

    // Sample color from colormap
    let base_color = textureSample(color_map_texture, color_map_sampler, t);

    // Check flags
    let show_lighting = (contour.flags & 2u) != 0u;
    let show_isolines = (contour.flags & 4u) != 0u;
    let aa_isolines = (contour.flags & 8u) != 0u;

    var final_color = base_color.rgb;

    // Apply lighting if enabled
    if (show_lighting) {
        final_color = apply_lighting(final_color, in.world_normal, in.world_position);
    }

    // Overlay isolines if enabled
    if (show_isolines && contour.num_levels > 0u) {
        var isoline_intensity: f32;
        if (aa_isolines) {
            isoline_intensity = compute_aa_isoline(in.scalar, contour.num_levels);
        } else {
            isoline_intensity = compute_simple_isoline(in.scalar, contour.num_levels);
        }

        // Blend with black for isolines
        let isoline_color = vec3<f32>(0.0, 0.0, 0.0);
        final_color = mix(final_color, isoline_color, isoline_intensity * 0.8);
    }

    return vec4<f32>(final_color, base_color.a);
}

// Flat contour (no lighting, smooth interpolation)
@fragment
fn fs_flat(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = normalize_scalar(in.scalar);
    return textureSample(color_map_texture, color_map_sampler, t);
}

// Banded contour (discrete levels)
@fragment
fn fs_banded(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = normalize_scalar(in.scalar);
    let banded_t = discretize_to_bands(t);
    let base_color = textureSample(color_map_texture, color_map_sampler, banded_t);

    let show_lighting = (contour.flags & 2u) != 0u;

    if (show_lighting) {
        let lit_color = apply_lighting(base_color.rgb, in.world_normal, in.world_position);
        return vec4<f32>(lit_color, base_color.a);
    }

    return base_color;
}

// Isolines only (with anti-aliasing)
@fragment
fn fs_isolines(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = normalize_scalar(in.scalar);
    let base_color = textureSample(color_map_texture, color_map_sampler, t);

    let aa_isolines = (contour.flags & 8u) != 0u;

    var isoline_intensity: f32;
    if (aa_isolines) {
        isoline_intensity = compute_aa_isoline(in.scalar, contour.num_levels);
    } else {
        isoline_intensity = compute_simple_isoline(in.scalar, contour.num_levels);
    }

    // Apply lighting
    let show_lighting = (contour.flags & 2u) != 0u;
    var final_color = base_color.rgb;
    if (show_lighting) {
        final_color = apply_lighting(final_color, in.world_normal, in.world_position);
    }

    // Blend isolines
    let isoline_color = vec3<f32>(0.0, 0.0, 0.0);
    final_color = mix(final_color, isoline_color, isoline_intensity);

    return vec4<f32>(final_color, base_color.a);
}

// Banded with isolines at boundaries
@fragment
fn fs_banded_isolines(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = normalize_scalar(in.scalar);
    let banded_t = discretize_to_bands(t);
    let base_color = textureSample(color_map_texture, color_map_sampler, banded_t);

    // Compute isoline at band boundaries
    let aa_isolines = (contour.flags & 8u) != 0u;
    var isoline_intensity: f32;
    if (aa_isolines) {
        isoline_intensity = compute_aa_isoline(in.scalar, contour.num_levels);
    } else {
        isoline_intensity = compute_simple_isoline(in.scalar, contour.num_levels);
    }

    let show_lighting = (contour.flags & 2u) != 0u;
    var final_color = base_color.rgb;
    if (show_lighting) {
        final_color = apply_lighting(final_color, in.world_normal, in.world_position);
    }

    // Add isolines at band boundaries
    let isoline_color = vec3<f32>(0.1, 0.1, 0.1);
    final_color = mix(final_color, isoline_color, isoline_intensity * 0.7);

    return vec4<f32>(final_color, base_color.a);
}
