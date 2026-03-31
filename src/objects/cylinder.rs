use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use crate::materials::Material;

pub struct Cylinder {
    base: nalgebra_glm::Vec3,
    radius: f32,
    material: Material,
    height: f32,
    axis: nalgebra_glm::Vec3,
}

impl Cylinder {
    pub fn new(base: nalgebra_glm::Vec3, top: nalgebra_glm::Vec3, radius: f32, material: Material) -> Self {
        let axis = (top - base).normalize();
        let height = (top - base).magnitude();
        
        Cylinder {
            base,
            radius,
            material,
            height,
            axis,
        }
    }
}

impl Object for Cylinder {
    fn intersect(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let oc = ray.origin - self.base;
        let axis = self.axis;

        // Decompose ray direction and oc into components parallel and perpendicular to axis
        let d_perp = ray.direction - ray.direction.dot(&axis) * axis;
        let oc_perp = oc - oc.dot(&axis) * axis;

        let a = d_perp.magnitude_squared();
        let b = 2.0 * d_perp.dot(&oc_perp);
        let c = oc_perp.magnitude_squared() - self.radius * self.radius;

        let mut best_t = t_max;
        let mut best_hit: Option<HitRecord> = None;

        // --- Side surface: test both intersections ---
        if a.abs() > 1e-8 {
            let discriminant = b * b - 4.0 * a * c;
            if discriminant >= 0.0 {
                let sqrt_d = discriminant.sqrt();
                for &t in &[(-b - sqrt_d) / (2.0 * a), (-b + sqrt_d) / (2.0 * a)] {
                    if t >= t_min && t < best_t {
                        let point = ray.point_at(t);
                        let h = (point - self.base).dot(&axis);
                        if h >= 0.0 && h <= self.height {
                            let point_on_axis = self.base + axis * h;
                            let normal = (point - point_on_axis).normalize();
                            best_t = t;
                            best_hit = Some(HitRecord {
                                t,
                                point,
                                normal,
                                material: self.material.clone(),
                            });
                        }
                    }
                }
            }
        }

        // --- Caps: intersect with the two bounding planes ---
        let denom = ray.direction.dot(&axis);
        if denom.abs() > 1e-8 {
            // Bottom cap (at base, outward normal = -axis)
            let t = -(oc.dot(&axis)) / denom;
            if t >= t_min && t < best_t {
                let point = ray.point_at(t);
                let v = point - self.base;
                if v.magnitude_squared() <= self.radius * self.radius {
                    best_t = t;
                    best_hit = Some(HitRecord {
                        t,
                        point,
                        normal: -axis,
                        material: self.material.clone(),
                    });
                }
            }

            // Top cap (at base + axis*height, outward normal = +axis)
            let top_center = self.base + axis * self.height;
            let t = (top_center - ray.origin).dot(&axis) / denom;
            if t >= t_min && t < best_t {
                let point = ray.point_at(t);
                let v = point - top_center;
                if v.magnitude_squared() <= self.radius * self.radius {
                    best_t = t;
                    best_hit = Some(HitRecord {
                        t,
                        point,
                        normal: axis,
                        material: self.material.clone(),
                    });
                }
            }
        }

        best_hit
    }
}