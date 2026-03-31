use crate::color::Color;

#[derive(Debug, Clone)]
pub enum LightType {
    Point,
    Directional,
}

#[derive(Debug, Clone)]
pub struct Light {
    pub position: nalgebra_glm::Vec3,
    pub color: Color,
    pub light_type: LightType,
    pub intensity: f32,
}

impl Light {
    pub fn new(position: nalgebra_glm::Vec3, color: Color, light_type: LightType, intensity: f32) -> Self {
        Light {
            position,
            color,
            light_type,
            intensity,
        }
    }
}