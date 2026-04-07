use crate::color::Color;

#[derive(Debug, Clone)]
pub struct Light {
    pub position: nalgebra_glm::Vec3,
    pub color: Color,
    pub intensity: f32,
}

impl Light {
    pub fn new(position: nalgebra_glm::Vec3, color: Color, intensity: f32) -> Self {
        Light { position, color, intensity }
    }
}