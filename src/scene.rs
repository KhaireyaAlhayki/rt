use crate::color::Color;
use crate::light::{Light, LightType};
use crate::materials::MaterialType;
use crate::objects::{HitRecord, Object};
use crate::ray::Ray;
use rand::Rng;

fn random_in_unit_sphere() -> nalgebra_glm::Vec3 {
    let mut rng = rand::thread_rng();
    loop {
        let p = nalgebra_glm::Vec3::new(
            rng.gen_range(-1.0_f32..1.0),
            rng.gen_range(-1.0_f32..1.0),
            rng.gen_range(-1.0_f32..1.0),
        );
        if p.magnitude_squared() < 1.0 {
            return p;
        }
    }
}

fn random_unit_vector() -> nalgebra_glm::Vec3 {
    random_in_unit_sphere().normalize()
}

fn reflect(v: nalgebra_glm::Vec3, n: nalgebra_glm::Vec3) -> nalgebra_glm::Vec3 {
    v - 2.0 * v.dot(&n) * n
}

fn refract(uv: nalgebra_glm::Vec3, n: nalgebra_glm::Vec3, etai_over_etat: f32) -> nalgebra_glm::Vec3 {
    let cos_theta = (-uv.dot(&n)).min(1.0);
    let r_out_perp = etai_over_etat * (uv + cos_theta * n);
    let r_out_parallel = -(1.0 - r_out_perp.magnitude_squared()).abs().sqrt() * n;
    r_out_perp + r_out_parallel
}

fn schlick(cosine: f32, ref_idx: f32) -> f32 {
    let r0 = ((1.0 - ref_idx) / (1.0 + ref_idx)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

pub struct Scene {
    objects: Vec<Box<dyn Object>>,
    lights: Vec<Light>,
    ambient_light: Color,
    pub reflections_enabled: bool,
    sky_brightness: f32,
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
            lights: Vec::new(),
            ambient_light: Color::new(0.1, 0.1, 0.1),
            reflections_enabled: true,
            sky_brightness: 1.0,
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn set_ambient_light(&mut self, color: Color) {
        self.ambient_light = color;
    }

    pub fn set_sky_brightness(&mut self, b: f32) {
        self.sky_brightness = b.clamp(0.0, 3.0);
    }

    pub fn trace_ray(&self, ray: &Ray, depth: usize) -> Color {
        if depth == 0 {
            return Color::black();
        }

        if let Some(hit) = self.find_closest_intersection(ray, 0.001, f32::MAX) {
            return self.calculate_lighting(&hit, ray, depth);
        }

        // Background: near-white at horizon, soft pale blue at zenith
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

    fn calculate_lighting(&self, hit: &HitRecord, ray: &Ray, depth: usize) -> Color {
        match &hit.material.material_type {
            MaterialType::Diffuse => {
                // Ambient term
                let mut result = self.ambient_light * hit.material.color;

                // Direct illumination: cast a shadow ray toward each light
                for light in &self.lights {
                    let to_light = light.position - hit.point;
                    let light_dist = to_light.magnitude();
                    let light_dir = to_light / light_dist; // unit vector toward light

                    let n_dot_l = hit.normal.dot(&light_dir);
                    if n_dot_l <= 0.0 {
                        continue; // light is behind the surface
                    }

                    // How far to check for occluders (full distance for Point, infinity for Directional)
                    let t_max = match light.light_type {
                        LightType::Point => light_dist,
                        LightType::Directional => f32::MAX,
                    };

                    // Shadow ray: offset slightly along normal to avoid self-intersection
                    let shadow_ray = Ray::new(hit.point + hit.normal * 0.001, light_dir);
                    if self.find_closest_intersection(&shadow_ray, 0.001, t_max).is_some() {
                        continue; // occluded → in shadow
                    }

                    // Lambertian diffuse contribution
                    result = result
                        + hit.material.color * light.color * (n_dot_l * light.intensity);
                }

                result
            }
            MaterialType::Reflective => {
                if !self.reflections_enabled {
                    let mut scatter_dir = hit.normal + random_unit_vector();
                    if scatter_dir.magnitude_squared() < 1e-8 { scatter_dir = hit.normal; }
                    let scatter_ray = Ray::new(hit.point + hit.normal * 0.001, scatter_dir);
                    return hit.material.color * self.trace_ray(&scatter_ray, depth - 1);
                }
                let reflected = reflect(ray.direction.normalize(), hit.normal);
                let fuzzed = reflected + hit.material.fuzz * random_in_unit_sphere();
                if fuzzed.dot(&hit.normal) > 0.0 {
                    let scatter_ray = Ray::new(hit.point + hit.normal * 0.001, fuzzed);
                    hit.material.color * self.trace_ray(&scatter_ray, depth - 1)
                } else {
                    Color::black()
                }
            }
            MaterialType::Refractive => {
                if !self.reflections_enabled {
                    let mut scatter_dir = hit.normal + random_unit_vector();
                    if scatter_dir.magnitude_squared() < 1e-8 { scatter_dir = hit.normal; }
                    let scatter_ray = Ray::new(hit.point + hit.normal * 0.001, scatter_dir);
                    return hit.material.color * self.trace_ray(&scatter_ray, depth - 1);
                }
                let ref_idx = hit.material.refractive_index;
                let unit_dir = ray.direction.normalize();
                let front_face = unit_dir.dot(&hit.normal) < 0.0;
                let outward_normal = if front_face { hit.normal } else { -hit.normal };
                let etai_over_etat = if front_face { 1.0 / ref_idx } else { ref_idx };

                let cos_theta = (-unit_dir.dot(&outward_normal)).min(1.0);
                let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

                let scatter_dir = if etai_over_etat * sin_theta > 1.0
                    || rand::random::<f32>() < schlick(cos_theta, etai_over_etat)
                {
                    reflect(unit_dir, outward_normal)
                } else {
                    refract(unit_dir, outward_normal, etai_over_etat)
                };

                let offset = if scatter_dir.dot(&hit.normal) > 0.0 {
                    hit.normal * 0.001
                } else {
                    -hit.normal * 0.001
                };
                let scatter_ray = Ray::new(hit.point + offset, scatter_dir);
                // Glass has no color attenuation
                Color::white() * self.trace_ray(&scatter_ray, depth - 1)
            }
        }
    }
}