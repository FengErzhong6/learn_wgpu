struct VertexInput{
    @location(0) position: vec3<f32>,
    @location(1) texture_coords: vec2<f32>,
}

struct VertexOutput{
    @builtin(position) pos: vec4<f32>,
    @location(0) texture_coords: vec2<f32>,
}

struct CameraUniform{
    view_proj: mat4x4<f32>,
}

struct ObjectUniform{
    model: mat4x4<f32>,
}

@group(0) @binding(0) var my_texture: texture_2d<f32>;
@group(0) @binding(1) var my_sampler: sampler;
@group(0) @binding(2) var<uniform> object: ObjectUniform;
@group(1) @binding(0) var<uniform> camera: CameraUniform;

@vertex
fn vs_main(model: VertexInput) -> VertexOutput{
    var vertex_output: VertexOutput;
    vertex_output.pos = camera.view_proj * object.model * vec4<f32>(model.position, 1.0);
    vertex_output.texture_coords = model.texture_coords;
    return vertex_output;
}

@fragment
fn fs_main(data: VertexOutput) -> @location(0) vec4<f32>{
    let texture_color = textureSample(my_texture, my_sampler, data.texture_coords);
    return texture_color;
}


