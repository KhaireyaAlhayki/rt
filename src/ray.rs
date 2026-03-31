#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: nalgebra_glm::Vec3,
    pub direction: nalgebra_glm::Vec3,
}

impl Ray {
    pub fn new(origin: nalgebra_glm::Vec3, direction: nalgebra_glm::Vec3) -> Self {
        Ray {
            origin,
            direction: direction.normalize(),
        }
    }

    pub fn point_at(&self, t: f32) -> nalgebra_glm::Vec3 {
        self.origin + self.direction * t
    }
}
