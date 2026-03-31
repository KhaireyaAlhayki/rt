use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use crate::materials::Material;

pub struct Cube {
    min: nalgebra_glm::Vec3,
    max: nalgebra_glm::Vec3,
    material: Material,
}

impl Cube {
    pub fn new(min: nalgebra_glm::Vec3, max: nalgebra_glm::Vec3, material: Material) -> Self {
        Cube { min, max, material }
    }
}

impl Object for Cube {
    fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let inv_dir = nalgebra_glm::vec3(1.0, 1.0, 1.0).component_div(&ray.direction);

        let t1 = (self.min.x - ray.origin.x) * inv_dir.x;
        let t2 = (self.max.x - ray.origin.x) * inv_dir.x;
        let t3 = (self.min.y - ray.origin.y) * inv_dir.y;
        let t4 = (self.max.y - ray.origin.y) * inv_dir.y;
        let t5 = (self.min.z - ray.origin.z) * inv_dir.z;
        let t6 = (self.max.z - ray.origin.z) * inv_dir.z;

        let tmin_x = t1.min(t2); let tmax_x = t1.max(t2);
        let tmin_y = t3.min(t4); let tmax_y = t3.max(t4);
        let tmin_z = t5.min(t6); let tmax_z = t5.max(t6);

        let tmin = tmin_x.max(tmin_y).max(tmin_z);
        let tmax = tmax_x.min(tmax_y).min(tmax_z);

        if tmax <= tmin || tmin >= t_max || tmax <= t_min {
            return None;
        }

        let t = if tmin > t_min { tmin } else { return None; };

        // Determine which slab the ray entered last — that face is the hit face.
        // Compare tmin against each axis tmin with a small epsilon.
        let eps = 1e-4;
        let normal = if (tmin - tmin_x).abs() < eps {
            if inv_dir.x >= 0.0 { nalgebra_glm::vec3(-1.0, 0.0, 0.0) } else { nalgebra_glm::vec3(1.0, 0.0, 0.0) }
        } else if (tmin - tmin_y).abs() < eps {
            if inv_dir.y >= 0.0 { nalgebra_glm::vec3(0.0, -1.0, 0.0) } else { nalgebra_glm::vec3(0.0, 1.0, 0.0) }
        } else {
            if inv_dir.z >= 0.0 { nalgebra_glm::vec3(0.0, 0.0, -1.0) } else { nalgebra_glm::vec3(0.0, 0.0, 1.0) }
        };

        let point = ray.point_at(t);
        Some(HitRecord { t, point, normal, material: self.material.clone() })
    }
}