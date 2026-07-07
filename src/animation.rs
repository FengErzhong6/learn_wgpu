pub enum Animation {
    None,
    RotateZ { speed: f32, angle: f32 },
}

impl Animation {
    pub fn rotate_z(speed: f32) -> Self {
        Self::RotateZ { speed, angle: 0.0 }
    }

    pub fn update_model_matrix(&mut self, delta_time: f32) -> glam::Mat4 {
        match self {
            Self::None => glam::Mat4::IDENTITY,
            Self::RotateZ { speed, angle } => {
                *angle += *speed * delta_time;
                glam::Mat4::from_rotation_z(*angle)
            }
        }
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::None
    }
}
