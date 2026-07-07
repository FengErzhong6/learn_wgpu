use glam::Quat;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};

use super::Camera;

pub struct CameraController {
    rotate_speed: f32,
    pan_speed: f32,
    zoom_speed: f32,
    min_distance: f32,
    max_distance: f32,
    left_mouse_pressed: bool,
    alt_pressed: bool,
    last_cursor_position: Option<(f64, f64)>,
    pending_orbit_delta: (f64, f64),
    pending_pan_delta: (f64, f64),
    pending_zoom_scroll: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            rotate_speed: 0.005,
            pan_speed: 0.0015,
            zoom_speed: 0.15,
            min_distance: 0.2,
            max_distance: 100.0,
            left_mouse_pressed: false,
            alt_pressed: false,
            last_cursor_position: None,
            pending_orbit_delta: (0.0, 0.0),
            pending_pan_delta: (0.0, 0.0),
            pending_zoom_scroll: 0.0,
        }
    }
}

impl CameraController {
    pub fn process_window_event(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::ModifiersChanged(modifiers) => {
                self.alt_pressed = modifiers.state().alt_key();
                false
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.left_mouse_pressed = *state == ElementState::Pressed;
                self.last_cursor_position = None;
                false
            }
            WindowEvent::CursorLeft { .. } => {
                self.left_mouse_pressed = false;
                self.last_cursor_position = None;
                false
            }
            WindowEvent::CursorMoved { position, .. } => {
                let current_position = (position.x, position.y);
                let Some(last_position) = self.last_cursor_position.replace(current_position)
                else {
                    return false;
                };

                if !self.left_mouse_pressed {
                    return false;
                }

                let delta_x = current_position.0 - last_position.0;
                let delta_y = current_position.1 - last_position.1;

                if self.alt_pressed {
                    self.pending_pan_delta.0 += delta_x;
                    self.pending_pan_delta.1 += delta_y;
                } else {
                    self.pending_orbit_delta.0 += delta_x;
                    self.pending_orbit_delta.1 += delta_y;
                }

                true
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let scroll = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 100.0,
                };

                self.pending_zoom_scroll += scroll;
                true
            }
            _ => false,
        }
    }

    pub fn update_camera(&mut self, camera: &mut Camera) -> bool {
        let mut changed = false;

        if self.pending_orbit_delta != (0.0, 0.0) {
            let (delta_x, delta_y) = self.pending_orbit_delta;
            self.pending_orbit_delta = (0.0, 0.0);
            self.orbit(camera, delta_x, delta_y);
            changed = true;
        }

        if self.pending_pan_delta != (0.0, 0.0) {
            let (delta_x, delta_y) = self.pending_pan_delta;
            self.pending_pan_delta = (0.0, 0.0);
            self.pan(camera, delta_x, delta_y);
            changed = true;
        }

        if self.pending_zoom_scroll != 0.0 {
            let scroll = self.pending_zoom_scroll;
            self.pending_zoom_scroll = 0.0;
            self.zoom(camera, scroll);
            changed = true;
        }

        changed
    }

    fn orbit(&self, camera: &mut Camera, delta_x: f64, delta_y: f64) {
        let offset = camera.eye - camera.target;
        let distance = offset.length();
        if distance <= f32::EPSILON {
            return;
        }

        let up = camera.up.normalize_or_zero();
        if up.length_squared() <= f32::EPSILON {
            return;
        }

        let yaw = Quat::from_axis_angle(up, -(delta_x as f32) * self.rotate_speed);
        let yawed_offset = yaw * offset;
        let forward = (-yawed_offset).normalize_or_zero();
        let right = forward.cross(up).normalize_or_zero();
        if right.length_squared() <= f32::EPSILON {
            return;
        }

        let pitch = Quat::from_axis_angle(right, -(delta_y as f32) * self.rotate_speed);
        let pitched_offset = pitch * yawed_offset;
        let pitched_forward = (-pitched_offset).normalize_or_zero();

        let final_offset = if pitched_forward.dot(up).abs() < 0.995 {
            pitched_offset
        } else {
            yawed_offset
        };

        camera.eye = camera.target + final_offset;
    }

    fn pan(&self, camera: &mut Camera, delta_x: f64, delta_y: f64) {
        let offset = camera.eye - camera.target;
        let distance = offset.length();
        if distance <= f32::EPSILON {
            return;
        }

        let forward = (camera.target - camera.eye).normalize_or_zero();
        let right = forward.cross(camera.up).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        if right.length_squared() <= f32::EPSILON || up.length_squared() <= f32::EPSILON {
            return;
        }

        let pan_scale = distance * self.pan_speed;
        let pan = (-right * delta_x as f32 + up * delta_y as f32) * pan_scale;
        camera.eye += pan;
        camera.target += pan;
    }

    fn zoom(&self, camera: &mut Camera, scroll: f32) {
        let offset = camera.eye - camera.target;
        let distance = offset.length();
        if distance <= f32::EPSILON {
            return;
        }

        let zoom_factor = (-scroll * self.zoom_speed).exp();
        let new_distance = (distance * zoom_factor).clamp(self.min_distance, self.max_distance);
        camera.eye = camera.target + offset.normalize() * new_distance;
    }
}
