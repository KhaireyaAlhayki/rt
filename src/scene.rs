use crate::color::Color;
use crate::light::Light;
use crate::materials::MaterialType;
use crate::objects::{HitRecord, Object};
use crate::ray::Ray;

pub struct Scene {
    objects: Vec<Box<dyn Object>>,
    lights: Vec<Light>,
    ambient_light: Color,
    sky_brightness: f32,
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
            lights: Vec::new(),
            ambient_light: Color::new(0.1, 0.1, 0.1),
            sky_brightness: 1.0,
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn set_sky_brightness(&mut self, b: f32) {
        self.sky_brightness = b.clamp(0.0, 3.0);
    }

    pub fn trace_ray(&self, ray: &Ray, depth: usize) -> Color {
        if depth == 0 {
            return Color::black();
        }

        if let Some(hit) = self.find_closest_intersection(ray, 0.001, f32::MAX) {
            return self.calculate_lighting(&hit);
        }

        let unit_dir = ray.direction.normalize();
        let t = (0.5 * (unit_dir.y + 1.0)).max(0.0);
        let sky = Color::new(1.0, 1.0, 1.0) * (1.0 - t) + Color::new(0.5, 0.7, 1.0) * t;
        sky * self.sky_brightness
    }

    fn find_closest_intersection(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let mut closest_t = t_max;
        let mut closest_hit: Option<HitRecord> = None;

        for object in &self.objects {
            if let Some(hit) = object.intersect(ray, t_min, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }

        closest_hit
    }

    fn calculate_lighting(&self, hit: &HitRecord) -> Color {
        match &hit.material.material_type {
            MaterialType::Diffuse => {
                let mut result = self.ambient_light * hit.material.color;

                for light in &self.lights {
                    let to_light = light.position - hit.point;
                    let light_dist = to_light.magnitude();
                    let light_dir = to_light / light_dist; // unit vector toward light

                    let n_dot_l = hit.normal.dot(&light_dir);
                    if n_dot_l <= 0.0 {
                        continue; // light is behind the surface
                    }

                    let t_max = light_dist;

                    let shadow_ray = Ray::new(hit.point + hit.normal * 0.001, light_dir);
                    if self.find_closest_intersection(&shadow_ray, 0.001, t_max).is_some() {
                        continue; 
                    }

                    result = result
                        + hit.material.color * light.color * (n_dot_l * light.intensity);
                }

                result
            }
        }
    }
}