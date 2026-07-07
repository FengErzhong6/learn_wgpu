use crate::wgpu_ctx::WgpuCtx;
use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

#[derive(Default)]
pub struct App<'window> {
    window: Option<Arc<Window>>,
    wgpu_ctx: Option<WgpuCtx<'window>>,
}

impl<'window> ApplicationHandler for App<'window> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let win_attr = Window::default_attributes().with_title("winit example");
            let window = event_loop
                .create_window(win_attr)
                .expect("fail to create the window.");
            let window = Arc::new(window);
            let wgpu_ctx = WgpuCtx::new(Arc::clone(&window));
            window.request_redraw();
            self.wgpu_ctx = Some(wgpu_ctx);
            self.window = Some(window);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let camera_changed = self
            .wgpu_ctx
            .as_mut()
            .is_some_and(|wgpu_ctx| wgpu_ctx.process_window_event(&event));
        let mut request_redraw = camera_changed;

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                request_redraw = false;
            }
            WindowEvent::RedrawRequested => {
                if let Some(wgpu_ctx) = self.wgpu_ctx.as_mut() {
                    wgpu_ctx.draw();
                }
                request_redraw = true;
            }
            WindowEvent::Resized(new_size) => {
                if let Some(wgpu_ctx) = self.wgpu_ctx.as_mut() {
                    wgpu_ctx.resize(new_size);
                    request_redraw = true;
                }
            }
            _ => {}
        }

        if request_redraw {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
        }
    }
}
