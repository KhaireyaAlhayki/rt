mod sphere;
mod cube;
mod plane;
mod cylinder;

pub use sphere::Sphere;
pub use cube::Cube;
pub use plane::Plane;
pub use cylinder::Cylinder;

use crate::materials::Material;
use crate::ray::Ray;

#[derive(Clone)]
pub struct HitRecord {
    pub t: f32,
    pub point: nalgebra_glm::Vec3,
    pub normal: nalgebra_glm::Vec3,
    pub material: Material,
}

pub trait Object: Send + Sync {
    fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord>;
}