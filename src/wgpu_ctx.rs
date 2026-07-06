use std::sync::Arc;
use std::borrow::Cow;
use pollster;
use wgpu::{self, naga::diagnostic_filter};
use wgpu::util::DeviceExt;
use winit::window::Window;
use image::{self, image_dimensions};
use crate::vertex::{self, VERTEX_LIST, INDEX_LIST};
use crate::texture;

pub struct WgpuCtx<'window>{
    surface: wgpu::Surface<'window>,
    surface_config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    vertex_index_buffer: wgpu::Buffer,
    texture_bind_group: wgpu::BindGroup,
}

impl<'window> WgpuCtx<'window> {
    pub async fn new_async(window: Arc<Window>) -> WgpuCtx<'window> {
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(Arc::clone(&window)).expect("fail to create the surface.");

        // 下面创建一个 adapter，adapter 是 真实GPU 的抽象，代表了一个物理设备。我们可以通过 adapter 来创建 device 和 queue。
        let request_adapter_options = wgpu::RequestAdapterOptions{
            power_preference: wgpu::PowerPreference::default(),
            force_fallback_adapter: false,
            compatible_surface: Some(&surface),
        };
        let adapter = instance.request_adapter(&request_adapter_options).await.expect("Failed to find an appropriate adapter.");

        // 通过adapter创建device和queue.
        let device_descriptor = wgpu::DeviceDescriptor{
            label: wgpu::Label::default(),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        };
        let (device, queue) = adapter.request_device(&device_descriptor).await.expect("Failed to create device");

        let window_size = window.inner_size();
        let window_width = window_size.width.max(1);
        let window_height = window_size.height.max(1);
        let surface_config = surface.get_default_config(&adapter, window_width, window_height).unwrap();
        surface.configure(&device, &surface_config);

        

        let bytes: &[u8] = bytemuck::cast_slice(VERTEX_LIST);
        let vertex_buffer_init_descriptor = wgpu::util::BufferInitDescriptor{
            label: None,
            contents: bytes,
            usage: wgpu::BufferUsages::VERTEX,
        };
        let vertex_buffer = device.create_buffer_init(&vertex_buffer_init_descriptor);

        let vertex_index_bytes: &[u8] = bytemuck::cast_slice(INDEX_LIST);
        let vertex_index_buffer_init_descriptor = wgpu::util::BufferInitDescriptor{
            label: None,
            contents: vertex_index_bytes,
            usage: wgpu::BufferUsages::INDEX,
        };
        let vertex_index_buffer = device.create_buffer_init(&vertex_index_buffer_init_descriptor);

        // 创建纹理
        let diffuse_bytes = include_bytes!("../img/tree.png");
        let diffuse_image = image::load_from_memory(diffuse_bytes).unwrap();
        let diffuse_texture = texture::Texture::from_image(&device, &queue, &diffuse_image, None).unwrap();
        let texture_bind_group_layout = texture::Texture::create_bind_group_layout(&device);
        let texture_bind_group = diffuse_texture.create_bind_group(&device, &texture_bind_group_layout);

        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor{
            label: None,
            bind_group_layouts: &[Some(&texture_bind_group_layout)],
            immediate_size: 0,
        });

        let render_pipeline = create_render_pipeline(&device, &render_pipeline_layout, surface_config.format);

        WgpuCtx{
            surface,
            surface_config,
            device,
            queue,
            render_pipeline,
            vertex_buffer,
            vertex_index_buffer,
            texture_bind_group,
        }
    }

    pub fn new(window: Arc<Window>) -> WgpuCtx<'window>{
        pollster::block_on(WgpuCtx::new_async(window))
    }

    pub fn draw(&mut self){
        let surface_texture = match self.surface.get_current_texture(){
            wgpu::CurrentSurfaceTexture::Success(surface_texutre) | wgpu::CurrentSurfaceTexture::Suboptimal(surface_texutre) => surface_texutre,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                println!("Timeout or Occluded, skip this frame.");
                return;
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost =>{
                println!("Outdated or Lost, reconfigure the surface.");
                self.surface.configure(&self.device, &self.surface_config);
                return;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                panic!("Validation error, please check the wgpu error log.");
            }
        };

        let texture_view_descriptor = wgpu::TextureViewDescriptor::default();
        let texture_view = surface_texture.texture.create_view(&texture_view_descriptor);

        let command_encoder_descriptor = wgpu::CommandEncoderDescriptor::default();
        let mut encoder = self.device.create_command_encoder(&command_encoder_descriptor);

        {
            let render_pass_descriptor = wgpu::RenderPassDescriptor{
                label: None,
                color_attachments: &[
                    Some(wgpu::RenderPassColorAttachment{
                        view: &texture_view,
                        resolve_target: None,
                        depth_slice: None,
                        ops: wgpu::Operations{
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLUE),
                            store: wgpu::StoreOp::Store,
                        },
                    })
                ],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            };
            let mut _r_pass = encoder.begin_render_pass(&render_pass_descriptor);
            _r_pass.set_pipeline(&self.render_pipeline);
            _r_pass.set_bind_group(0, &self.texture_bind_group, &[]);
            _r_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            _r_pass.set_index_buffer(self.vertex_index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            _r_pass.draw_indexed(0..INDEX_LIST.len() as u32, 0, 0..1);
            _r_pass.draw(0..VERTEX_LIST.len() as u32, 0..1);
        }
        self.queue.submit(Some(encoder.finish()));
        surface_texture.present();
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>){
        let new_width = new_size.width.max(1);
        let new_height = new_size.height.max(1);
        self.surface_config.width = new_width;
        self.surface_config.height = new_height;
        self.surface.configure(&self.device, &self.surface_config);
    }

}

fn create_render_pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, swap_chain_format: wgpu::TextureFormat) -> wgpu::RenderPipeline{
    let shader_module_descriptor = wgpu::ShaderModuleDescriptor{
        label: None,
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(include_str!("../shader/test.wgsl"))),
    };
    let shader = device.create_shader_module(shader_module_descriptor);

    let render_pipeline_descriptor = wgpu::RenderPipelineDescriptor{
        label: None,
        layout: Some(layout),
        vertex: wgpu::VertexState{
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[vertex::create_vertex_buffer_layout()],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        primitive: wgpu::PrimitiveState{
            topology: wgpu::PrimitiveTopology::TriangleList,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState{
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(swap_chain_format.into())],
        }),
        depth_stencil: None, 
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    };
    device.create_render_pipeline(&render_pipeline_descriptor)
}