use crate::color::Color;

#[derive(Debug, Clone)]
pub enum MaterialType {
    Diffuse,
}

#[derive(Debug, Clone)]
pub struct Material {
    pub color: Color,
    pub material_type: MaterialType,
}

impl Material {
    pub fn new(color: Color, material_type: MaterialType) -> Self {
        Material { color, material_type }
    }
}