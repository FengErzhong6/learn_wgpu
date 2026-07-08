use crate::animation::Animation;
use crate::instance::Instance;
use crate::texture::TexturedObject;
use crate::vertex::Vertex;

pub enum RenderObject {
    Textured(TexturedObject),
}

impl RenderObject {
    pub fn textured_from_image(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_bind_group_layout: &wgpu::BindGroupLayout,
        vertices: &[Vertex],
        indices: &[u16],
        image: &image::DynamicImage,
        label: Option<&str>,
        animation: Animation,
        instances: Vec<Instance>,
    ) -> anyhow::Result<Self> {
        Ok(Self::Textured(TexturedObject::from_image(
            device,
            queue,
            texture_bind_group_layout,
            vertices,
            indices,
            image,
            label,
            animation,
            instances,
        )?))
    }

    pub fn update(&mut self, queue: &wgpu::Queue, delta_time: f32) {
        match self {
            RenderObject::Textured(object) => object.update(queue, delta_time),
        }
    }

    pub fn draw<'pass>(&'pass self, render_pass: &mut wgpu::RenderPass<'pass>) {
        match self {
            RenderObject::Textured(object) => object.draw(render_pass),
        }
    }
}
