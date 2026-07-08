struct VertexInput{
    @location(0) position: vec3<f32>,
    @location(1) texture_coords: vec2<f32>,
}

struct InstanceInput{
    @location(5) instance_model_matrix_0: vec4<f32>,
    @location(6) instance_model_matrix_1: vec4<f32>,
    @location(7) instance_model_matrix_2: vec4<f32>,
    @location(8) instance_model_matrix_3: vec4<f32>,
}

struct VertexOutput{
    @builtin(position) pos: vec4<f32>,
    @location(0) texture_coords: vec2<f32>,
}

struct CameraUniform{
    view_proj: mat4x4<f32>,
}

struct ModelUniform{
    model: mat4x4<f32>,
}

@group(0) @binding(0) var my_texture: texture_2d<f32>;
@group(0) @binding(1) var my_sampler: sampler;
@group(0) @binding(2) var<uniform> model_uniform: ModelUniform;
@group(1) @binding(0) var<uniform> camera: CameraUniform;

@vertex
fn vs_main(
    model: VertexInput,
    instance: InstanceInput
) -> VertexOutput{
    let instance_model_matrix = mat4x4<f32>(
        instance.instance_model_matrix_0,
        instance.instance_model_matrix_1,
        instance.instance_model_matrix_2,
        instance.instance_model_matrix_3
    );

    var out: VertexOutput;
    out.texture_coords = model.texture_coords;
    out.pos = camera.view_proj * instance_model_matrix * model_uniform.model * vec4<f32>(model.position, 1.0);
    return out;
}

@fragment
fn fs_main(data: VertexOutput) -> @location(0) vec4<f32>{
    let texture_color = textureSample(my_texture, my_sampler, data.texture_coords);
    return texture_color;
}
