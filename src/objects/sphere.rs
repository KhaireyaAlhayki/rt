use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use crate::materials::Material;

pub struct Sphere {
    center: nalgebra_glm::Vec3,
    radius: f32,
    material: Material,
}

impl Sphere {
    pub fn new(center: nalgebra_glm::Vec3, radius: f32, material: Material) -> Self {
        Sphere {
            center,
            radius,
            material,
        }
    }
}

impl Object for Sphere {
    fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(&ray.direction);
        let b = oc.dot(&ray.direction);
        let c = oc.dot(&oc) - self.radius * self.radius;
        let discriminant = b * b - a * c;

        if discriminant > 0.0 {
            let sqrt_d = discriminant.sqrt();
            let mut t = (-b - sqrt_d) / a;
            if t < t_min || t > t_max {
                t = (-b + sqrt_d) / a;
                if t < t_min || t > t_max {
                    return None;
                }
            }

            let point = ray.point_at(t);
            let normal = (point - self.center) / self.radius;

            Some(HitRecord {
                t,
                point,
                normal,
                material: self.material.clone(),
            })
        } else {
            None
        }
    }
}