// Contour rendering shader for KooDynaViewer
// Supports scalar value visualization with color mapping

// Camera uniform buffer
struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

// Light uniform buffer
struct LightUniform {
    direction: vec4<f32>,
    ambient: vec4<f32>,
    diffuse: vec4<f32>,
    specular: vec4<f32>,
};

@group(0) @binding(1)
var<uniform> light: LightUniform;

// Contour uniform buffer
struct ContourUniform {
    min_value: f32,
    max_value: f32,
    num_levels: u32,
    flags: u32, // bit 0: reversed, bit 1: show_lighting
};

@group(0) @binding(2)
var<uniform> contour: ContourUniform;

// Color map texture (1D)
@group(0) @binding(3)
var color_map_texture: texture_1d<f32>;

@group(0) @binding(4)
var color_map_sampler: sampler;

// Vertex input with scalar value
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) scalar: f32, // Scalar value for contour
};

// Vertex output / Fragment input
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) scalar: f32,
};

// Vertex shader
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.world_position = in.position;
    out.world_normal = normalize(in.normal);
    out.scalar = in.scalar;

    return out;
}

// Map scalar value to normalized [0, 1] range
fn normalize_scalar(value: f32) -> f32 {
    let range = contour.max_value - contour.min_value;
    if (abs(range) < 0.0001) {
        return 0.5;
    }

    var t = (value - contour.min_value) / range;
    t = clamp(t, 0.0, 1.0);

    // Apply discrete levels if specified
    if (contour.num_levels > 0u) {
        let step = 1.0 / f32(contour.num_levels);
        t = floor(t / step) * step + step * 0.5;
        t = clamp(t, 0.0, 1.0);
    }

    // Reverse if flag is set
    if ((contour.flags & 1u) != 0u) {
        t = 1.0 - t;
    }

    return t;
}

// Fragment shader with contour coloring and lighting
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Get color from color map
    let t = normalize_scalar(in.scalar);
    let base_color = textureSample(color_map_texture, color_map_sampler, t);

    // Check if lighting is enabled
    let show_lighting = (contour.flags & 2u) != 0u;

    if (!show_lighting) {
        return base_color;
    }

    // Apply Phong lighting
    let normal = normalize(in.world_normal);
    let light_dir = normalize(light.direction.xyz);
    let view_dir = normalize(camera.camera_pos.xyz - in.world_position);

    // Ambient
    let ambient = light.ambient.rgb * base_color.rgb;

    // Diffuse
    let diff = max(dot(normal, light_dir), 0.0);
    let diffuse = light.diffuse.rgb * diff * base_color.rgb;

    // Specular (Blinn-Phong)
    let halfway = normalize(light_dir + view_dir);
    let spec = pow(max(dot(normal, halfway), 0.0), 32.0);
    let specular = light.specular.rgb * spec * 0.3;

    // Combine
    let result = ambient + diffuse + specular;

    return vec4<f32>(result, base_color.a);
}

// Fragment shader without lighting (flat contour)
@fragment
fn fs_flat(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = normalize_scalar(in.scalar);
    return textureSample(color_map_texture, color_map_sampler, t);
}

// Isolines fragment shader
@fragment
fn fs_isolines(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = normalize_scalar(in.scalar);
    let base_color = textureSample(color_map_texture, color_map_sampler, t);

    // Calculate isoline factor
    if (contour.num_levels > 0u) {
        let step = 1.0 / f32(contour.num_levels);
        let frac = fract(t / step);

        // Create isoline effect near level boundaries
        let line_width = 0.05;
        if (frac < line_width || frac > (1.0 - line_width)) {
            return vec4<f32>(0.0, 0.0, 0.0, 1.0); // Black isolines
        }
    }

    return base_color;
}
