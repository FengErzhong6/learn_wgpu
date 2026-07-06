mod app;
mod wgpu_ctx;
mod vertex;
mod texture;
use winit::{error::EventLoopError, event_loop::{ControlFlow, EventLoop}};

fn main() -> Result<(), EventLoopError>{
    let event_loop = EventLoop::new().expect("fail to create eventloop.");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = app::App::default();
    event_loop.run_app(&mut app)
}
