use bytemuck;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    position: [f32; 3],
    texture_coords: [f32; 2],
}

pub const VERTEX_LIST: &[Vertex] = &[
    Vertex {
        position: [-0.0868241, 0.49240386, 0.0],
        texture_coords: [0.4131759, 1.0 - 0.99240386],
    }, // A
    Vertex {
        position: [-0.49513406, 0.06958647, 0.0],
        texture_coords: [0.0048659444, 1.0 - 0.56958647],
    }, // B
    Vertex {
        position: [-0.21918549, -0.44939706, 0.0],
        texture_coords: [0.28081453, 1.0 - 0.05060294],
    }, // C
    Vertex {
        position: [0.35966998, -0.3473291, 0.0],
        texture_coords: [0.85967, 1.0 - 0.1526709],
    }, // D
    Vertex {
        position: [0.44147372, 0.2347359, 0.0],
        texture_coords: [0.9414737, 1.0 - 0.7347359],
    }, // E
];

pub const INDEX_LIST: &[u16] = &[0, 1, 4, 1, 2, 4, 2, 3, 4];

pub fn create_vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &[
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            },
            wgpu::VertexAttribute {
                offset: std::mem::size_of::<[f32; 3]>() as u64,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x2,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn align() {
        #[repr(C)]
        pub struct Data {
            age: u8,
            id: i64,
            pos: [f32; 3],
        }
        print!("size of Data: {}", std::mem::size_of::<Data>());
        assert!(std::mem::size_of::<Data>() == 32);
    }
}
