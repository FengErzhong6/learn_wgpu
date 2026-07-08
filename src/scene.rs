use crate::{
    animation::Animation,
    camera::{Camera, CameraBinding, CameraController},
    instance::Instance,
    render_object::RenderObject,
    vertex::{INDEX_LIST, VERTEX_LIST},
};
use winit::event::WindowEvent;

const NUM_INSTANCES_PER_ROW: u32 = 10;

pub struct Scene {
    objects: Vec<RenderObject>,
    camera_binding: CameraBinding,
    camera_controller: CameraController,
}

impl Scene {
    pub fn new(
        objects: Vec<RenderObject>,
        camera_binding: CameraBinding,
        camera_controller: CameraController,
    ) -> Self {
        Self {
            objects,
            camera_binding,
            camera_controller,
        }
    }

    pub fn demo_textured_pentagon(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture_bind_group_layout: &wgpu::BindGroupLayout,
        camera_bind_group_layout: &wgpu::BindGroupLayout,
        config: &wgpu::SurfaceConfiguration,
    ) -> Self {
        let image =
            image::load_from_memory(include_bytes!("../img/tree.png")).expect("fail to load image");
        let instances = Self::create_demo_instances();
        let object = RenderObject::textured_from_image(
            device,
            queue,
            texture_bind_group_layout,
            VERTEX_LIST,
            INDEX_LIST,
            &image,
            Some("tree image texture"),
            Animation::rotate_z(1.0),
            instances,
        )
        .expect("fail to create textured object");

        let camera = Camera::default_from_surface(config);

        Self::new(
            vec![object],
            CameraBinding::new(device, camera_bind_group_layout, camera),
            CameraController::default(),
        )
    }

    fn create_demo_instances() -> Vec<Instance> {
        let instance_displacement = glam::Vec3::new(
            NUM_INSTANCES_PER_ROW as f32 * 0.5,
            0.0,
            NUM_INSTANCES_PER_ROW as f32 * 0.5,
        );

        (0..NUM_INSTANCES_PER_ROW)
            .flat_map(|z| {
                (0..NUM_INSTANCES_PER_ROW).map(move |x| {
                    let position = glam::Vec3::new(x as f32, 0.0, z as f32) - instance_displacement;
                    let rotation = if position.length().abs() <= f32::EPSILON {
                        glam::Quat::IDENTITY
                    } else {
                        glam::Quat::from_axis_angle(
                            position.normalize(),
                            std::f32::consts::FRAC_PI_4,
                        )
                    };

                    Instance { position, rotation }
                })
            })
            .collect()
    }

    pub fn objects(&self) -> &[RenderObject] {
        &self.objects
    }

    pub fn update(&mut self, queue: &wgpu::Queue, delta_time: f32) {
        self.camera_controller
            .update_camera(&mut self.camera_binding.camera);
        self.camera_binding.update(queue);

        for object in &mut self.objects {
            object.update(queue, delta_time);
        }
    }

    pub fn process_window_event(&mut self, event: &WindowEvent) -> bool {
        self.camera_controller.process_window_event(event)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.camera_binding.camera.aspect = width.max(1) as f32 / height.max(1) as f32;
    }

    pub fn camera_binding(&self) -> &CameraBinding {
        &self.camera_binding
    }
}
