// Section plane shader for KooDynaViewer
// Clips geometry against a plane and optionally renders the cut surface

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

// Section plane uniform buffer
struct SectionUniform {
    // Plane equation: ax + by + cz + d = 0
    // plane.xyz = normal, plane.w = distance from origin
    plane: vec4<f32>,
    // Section plane color (for cap rendering)
    cap_color: vec4<f32>,
    // Flags: bit 0 = enabled, bit 1 = show_cap, bit 2 = flip
    flags: u32,
    _padding: vec3<u32>,
};

@group(0) @binding(2)
var<uniform> section: SectionUniform;

// Vertex input
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};

// Vertex output / Fragment input
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) plane_distance: f32,
};

// Calculate signed distance from plane
fn plane_distance(position: vec3<f32>) -> f32 {
    return dot(position, section.plane.xyz) + section.plane.w;
}

// Vertex shader
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.world_position = in.position;
    out.world_normal = normalize(in.normal);
    out.color = in.color;
    out.plane_distance = plane_distance(in.position);

    return out;
}

// Fragment shader with section plane clipping
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Check if section plane is enabled
    let enabled = (section.flags & 1u) != 0u;
    let flip = (section.flags & 4u) != 0u;

    if (enabled) {
        let dist = in.plane_distance;
        // Discard fragments on one side of the plane
        if (flip) {
            if (dist > 0.0) {
                discard;
            }
        } else {
            if (dist < 0.0) {
                discard;
            }
        }
    }

    // Apply Phong lighting
    let normal = normalize(in.world_normal);
    let light_dir = normalize(light.direction.xyz);
    let view_dir = normalize(camera.camera_pos.xyz - in.world_position);

    // Ambient
    let ambient = light.ambient.rgb * in.color.rgb;

    // Diffuse
    let diff = max(dot(normal, light_dir), 0.0);
    let diffuse = light.diffuse.rgb * diff * in.color.rgb;

    // Specular (Blinn-Phong)
    let halfway = normalize(light_dir + view_dir);
    let spec = pow(max(dot(normal, halfway), 0.0), 32.0);
    let specular = light.specular.rgb * spec * 0.3;

    // Combine
    let result = ambient + diffuse + specular;

    return vec4<f32>(result, in.color.a);
}

// Fragment shader for section cap (flat colored)
@fragment
fn fs_cap(in: VertexOutput) -> @location(0) vec4<f32> {
    // Use section plane normal for lighting
    let normal = normalize(section.plane.xyz);
    let light_dir = normalize(light.direction.xyz);
    let view_dir = normalize(camera.camera_pos.xyz - in.world_position);

    // Ambient
    let ambient = light.ambient.rgb * section.cap_color.rgb;

    // Diffuse (two-sided)
    let diff = abs(dot(normal, light_dir));
    let diffuse = light.diffuse.rgb * diff * section.cap_color.rgb;

    // Combine
    let result = ambient + diffuse;

    return vec4<f32>(result, section.cap_color.a);
}

// Simple fragment shader without clipping (for debugging)
@fragment
fn fs_simple(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
