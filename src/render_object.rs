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
    ) -> anyhow::Result<Self> {
        Ok(Self::Textured(TexturedObject::from_image(
            device,
            queue,
            texture_bind_group_layout,
            vertices,
            indices,
            image,
            label,
        )?))
    }

    pub fn draw<'pass>(&'pass self, render_pass: &mut wgpu::RenderPass<'pass>) {
        match self {
            RenderObject::Textured(object) => object.draw(render_pass),
        }
    }
}
