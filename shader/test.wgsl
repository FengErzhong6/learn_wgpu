struct VertexInput{
    @location(0) position: vec3<f32>,
    @location(1) texture_coords: vec2<f32>,
}

struct VertexOutput{
    @builtin(position) pos: vec4<f32>,
    @location(0) texture_coords: vec2<f32>,
}

@vertex
fn vs_main(model: VertexInput) -> VertexOutput{
    var vertex_output: VertexOutput;
    vertex_output.pos = vec4<f32>(model.position, 1.0);
    vertex_output.texture_coords = model.texture_coords;
    return vertex_output;
}

@group(0) @binding(0) var my_texture: texture_2d<f32>;
@group(0) @binding(1) var my_sampler: sampler;

@fragment
fn fs_main(data: VertexOutput) -> @location(0) vec4<f32>{
    let texture_color = textureSample(my_texture, my_sampler, data.texture_coords);
    return texture_color;
}


