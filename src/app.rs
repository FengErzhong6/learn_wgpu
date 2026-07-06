use winit::{application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop, window::{Window, WindowId}};
use crate::wgpu_ctx::WgpuCtx;
use std::sync::Arc;

#[derive(Default)]
pub struct App<'window>{
    window: Option<Arc<Window>>,
    wgpu_ctx: Option<WgpuCtx<'window>>,
}

impl<'window> ApplicationHandler for App<'window>{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none(){
            let win_attr = Window::default_attributes().with_title("winit example");
            let window = event_loop.create_window(win_attr).expect("fail to create the window.");
            let window = Arc::new(window);
            let wgpu_ctx = WgpuCtx::new(Arc::clone(&window));
            self.wgpu_ctx = Some(wgpu_ctx);
            self.window = Some(window);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    )
    {
        match event{
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(wgpu_ctx) = self.wgpu_ctx.as_mut(){
                    wgpu_ctx.draw();
                }
            }
            WindowEvent::Resized(new_size) =>{
                if let (Some(window), Some(wgpu_ctx)) = (self.window.as_ref(), self.wgpu_ctx.as_mut()){
                    wgpu_ctx.resize(new_size);
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}