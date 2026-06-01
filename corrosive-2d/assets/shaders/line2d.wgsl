struct VertexOutput {
    @builtin(position) clip_position : vec4 <f32>,
    @location(0) uv : vec2 <f32>,
    @location(1) color: vec4<f32>
};

struct VertexInput {
    @builtin(vertex_index) vertex_idx: u32,
    @location(0) start: vec2<f32>,
    @location(1) end: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) thickness: f32,
}

@group(0) @binding(0)
var<uniform> transform_matrix : mat4x4<f32>;
@group(0) @binding(1)
var<uniform> view_matrix: mat4x4<f32>;
@group(0) @binding(2)
var<uniform> projection_matrix: mat4x4<f32>;

@group(1) @binding(0)
var<uniform> resolution : vec2<f32>;

@group(2) @binding(0)
var<uniform> color : vec4<f32>;


@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    // Get line direction and perpendicular
    let dir = input.end - input.start;
    let length = length(dir);
    let norm_dir = dir / length;
    let perp = vec2(-norm_dir.y, norm_dir.x);

    // Calculate vertex positions for a thick line quad
    // Vertex layout: 0=start-left, 1=start-right, 2=end-left, 3=end-right
    let half_thick = input.thickness * 0.5;
    let offset = perp * half_thick;

    var pos: vec2<f32>;
    var uv: vec2<f32>;
    if input.vertex_idx == 0u {
        pos = input.start - offset;
        uv = vec2(0.0,0.0);
    } else if input.vertex_idx == 1u {
        pos = input.start + offset;
        uv = vec2(1.0,0.0);
    } else if input.vertex_idx == 2u {
        pos = input.end - offset;
        uv = vec2(0.0,1.0);
    } else {
        pos = input.end + offset;
        uv = vec2(1.0,1.0);
    }

    var output:VertexOutput;

    let world_pos = transform_matrix * vec4f(pos, 0.0, 1.0);
    let view_pos = view_matrix * world_pos;
    output.clip_position = projection_matrix * view_pos;

    output.uv = uv;
    output.color = input.color;
    return output;
}

// Fragment Shader
@fragment
fn fs_main(input: VertexOutput,) -> @location(0) vec4<f32> {

    let final_color = input.color * color;

    return final_color;
}

