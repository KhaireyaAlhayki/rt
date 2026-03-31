use crate::ray::Ray;

pub struct Camera {
    origin: nalgebra_glm::Vec3,
    lower_left_corner: nalgebra_glm::Vec3,
    horizontal: nalgebra_glm::Vec3,
    vertical: nalgebra_glm::Vec3,
}

impl Camera {
    pub fn new(
        lookfrom: nalgebra_glm::Vec3,
        lookat: nalgebra_glm::Vec3,
        vup: nalgebra_glm::Vec3,
        vfov: f32,
        aspect_ratio: f32,
    ) -> Self {
        let theta = vfov.to_radians();
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        let w = (lookfrom - lookat).normalize();
        let u = vup.cross(&w).normalize();
        let v = w.cross(&u);

        let origin = lookfrom;
        let horizontal = u * viewport_width;
        let vertical = v * viewport_height;
        let lower_left_corner = origin - horizontal / 2.0 - vertical / 2.0 - w;

        Camera {
            origin,
            lower_left_corner,
            horizontal,
            vertical,
        }
    }

    pub fn get_ray(&self, u: f32, v: f32) -> Ray {
        let direction = self.lower_left_corner + self.horizontal * u + self.vertical * v - self.origin;
        Ray::new(self.origin, direction)
    }
}