use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use crate::materials::Material;

pub struct Plane {
    point: nalgebra_glm::Vec3,
    normal: nalgebra_glm::Vec3,
    material: Material,
}

impl Plane {
    pub fn new(point: nalgebra_glm::Vec3, normal: nalgebra_glm::Vec3, material: Material) -> Self {
        Plane {
            point,
            normal: normal.normalize(),
            material,
        }
    }
}

impl Object for Plane {
    fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let denominator = ray.direction.dot(&self.normal);
        
        if denominator.abs() > 1e-6 {
            let t = (self.point - ray.origin).dot(&self.normal) / denominator;
            
            if t > t_min && t < t_max {
                let point = ray.point_at(t);
                
                return Some(HitRecord {
                    t,
                    point,
                    normal: self.normal,
                    material: self.material.clone(),
                });
            }
        }
        
        None
    }
}