struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
};
struct VertexOutput {
    @builtin(position) clip_position : vec4 <f32>,
    @location(0) uv : vec2 <f32>
};

@group(0) @binding(0)
var<uniform> transform_matrix : mat4x4<f32>;
@group(0) @binding(1)
var<uniform> view_matrix: mat4x4<f32>;
@group(0) @binding(2)
var<uniform> projection_matrix: mat4x4<f32>;
@group(0) @binding(3)
var diffuse_texture: texture_2d<f32>;
@group(0) @binding(4)
var diffuse_sampler: sampler;

@group(1) @binding(0)
var<uniform> resolution : vec2<f32>;

@group(2) @binding(0)
var<uniform> color : vec4<f32>;


@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    let world_pos = transform_matrix * vec4<f32>(input.position, 1.0);
    let view_pos = view_matrix * world_pos;
    output.clip_position = projection_matrix * view_pos;

    output.uv = input.uv;
    return output;
}

// Fragment Shader
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Sample texture
    let tex_color = textureSample(
        diffuse_texture,
        diffuse_sampler,
        input.uv
    );

    // Apply color tint
    let final_color = tex_color * color;

    return final_color;
}

