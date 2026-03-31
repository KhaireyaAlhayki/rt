use crate::color::Color;

#[derive(Debug, Clone)]
pub enum MaterialType {
    Diffuse,
    Reflective,
    Refractive,
}

#[derive(Debug, Clone)]
pub struct Material {
    pub color: Color,
    pub ambient: f32,
    pub diffuse: f32,
    pub specular: f32,
    pub shininess: f32,
    pub material_type: MaterialType,
    pub refractive_index: f32,
    /// Metal fuzz: 0.0 = perfect mirror, 1.0 = very rough
    pub fuzz: f32,
}

impl Material {
    pub fn new(
        color: Color,
        ambient: f32,
        diffuse: f32,
        specular: f32,
        shininess: f32,
        material_type: MaterialType,
    ) -> Self {
        Material {
            color,
            ambient,
            diffuse,
            specular,
            shininess,
            material_type,
            refractive_index: 1.5,
            fuzz: 0.0,
        }
    }

    pub fn with_fuzz(mut self, fuzz: f32) -> Self {
        self.fuzz = fuzz.clamp(0.0, 1.0);
        self
    }

    pub fn with_ior(mut self, ior: f32) -> Self {
        self.refractive_index = ior;
        self
    }
}