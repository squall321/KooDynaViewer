// Mesh rendering shader for KooDynaViewer
// Supports Phong lighting with per-vertex colors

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
};

// Vertex shader
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.world_position = in.position;
    out.world_normal = normalize(in.normal);
    out.color = in.color;

    return out;
}

// Fragment shader with Phong lighting
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Normalize inputs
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

// Simple fragment shader without lighting (for wireframe, etc.)
@fragment
fn fs_simple(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
