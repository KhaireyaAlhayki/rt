use crate::camera::Camera;
use crate::color::Color;
use crate::light::Light;
use crate::materials::{Material, MaterialType};
use crate::objects::{Cube, Cylinder, Plane, Sphere};
use crate::renderer::render_scene;
use crate::scene::Scene;
use std::io;

pub fn render_scene_cli(
    scene_id: usize,
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    output_file: &str,
) -> io::Result<()> {
    let (scene, camera, label) = match scene_id {
        1 => (make_scene_1(), make_camera_1(width, height), "Scene 1: Single Sphere"),
        2 => (make_scene_2(), make_camera_2(width, height), "Scene 2: Plane and Cube"),
        3 => (make_scene_3(), make_camera_3(width, height), "Scene 3: All objects"),
        4 => (make_scene_4(), make_camera_4(width, height), "Scene 4: All objects, alternate view"),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "scene_id must be 1..=4")),
    };
    eprintln!("Rendering {}...", label);
    render_scene(&scene, &camera, width, height, samples, max_depth, true, output_file)?;
    Ok(())
}

pub fn render_scene_1(width: usize, height: usize, samples: usize, max_depth: usize, filename: &str) -> io::Result<()> {
    eprintln!("Rendering Scene 1: Single Sphere...");
    render_scene(&make_scene_1(), &make_camera_1(width, height), width, height, samples, max_depth, true, filename)
}

pub fn render_scene_2(width: usize, height: usize, samples: usize, max_depth: usize, filename: &str) -> io::Result<()> {
    eprintln!("Rendering Scene 2: Plane and Cube (lower brightness)...");
    render_scene(&make_scene_2(), &make_camera_2(width, height), width, height, samples, max_depth, true, filename)
}

pub fn render_scene_3(width: usize, height: usize, samples: usize, max_depth: usize, filename: &str) -> io::Result<()> {
    eprintln!("Rendering Scene 3: All objects...");
    render_scene(&make_scene_3(), &make_camera_3(width, height), width, height, samples, max_depth, true, filename)
}

pub fn render_scene_4(width: usize, height: usize, samples: usize, max_depth: usize, filename: &str) -> io::Result<()> {
    eprintln!("Rendering Scene 4: All objects from different perspective...");
    render_scene(&make_scene_4(), &make_camera_4(width, height), width, height, samples, max_depth, true, filename)
}

fn make_scene_1() -> Scene {
    let mut scene = Scene::new();

    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.45, 0.45, 0.45), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(0.0, 0.0, -4.0),
        1.0,
        Material::new(Color::new(0.9, 0.15, 0.15), MaterialType::Diffuse),
    )));
    scene.set_sky_brightness(1.0);
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        1.0,
    ));
    scene
}

fn make_camera_1(width: usize, height: usize) -> Camera {
    Camera::new(
        nalgebra_glm::Vec3::new(0.0, 1.0, 3.0),
        nalgebra_glm::Vec3::new(0.0, 0.0, -4.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        50.0,
        width as f32 / height as f32,
    )
}

fn make_scene_2() -> Scene {
    let mut scene = Scene::new();

    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.48, 0.48, 0.48), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(-1.0, -1.0, -4.5),
        nalgebra_glm::Vec3::new(1.0, 1.0, -2.5),
        Material::new(Color::new(0.15, 0.35, 0.85), MaterialType::Diffuse),
    )));
    
    scene.set_sky_brightness(0.45);
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        0.5,
    ));
    scene
}

fn make_camera_2(width: usize, height: usize) -> Camera {
    Camera::new(
        nalgebra_glm::Vec3::new(0.0, 1.19, 6.9),
        nalgebra_glm::Vec3::new(0.0, 0.0, -5.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        50.0,
        width as f32 / height as f32,
    )
}

fn make_scene_3() -> Scene {
    let mut scene = Scene::new();

    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.48, 0.48, 0.48), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(-2.5, 0.0, -5.0),
        1.0,
        Material::new(Color::new(0.9, 0.15, 0.15), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(0.8, -1.0, -6.0),
        nalgebra_glm::Vec3::new(2.8, 1.0, -4.0),
        Material::new(Color::new(0.2, 0.4, 0.9), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Cylinder::new(
        nalgebra_glm::Vec3::new(-0.2, -1.0, -4.5),
        nalgebra_glm::Vec3::new(-0.2,  1.2, -4.5),
        0.7,
        Material::new(Color::new(0.1, 0.8, 0.3), MaterialType::Diffuse),
    )));
    scene.set_sky_brightness(1.0);
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        1.0,
    ));
    scene
}

fn make_camera_3(width: usize, height: usize) -> Camera {
    Camera::new(
        nalgebra_glm::Vec3::new(0.0, 1.8, 3.5),
        nalgebra_glm::Vec3::new(-0.2, -0.2, -4.5),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        50.0,
        width as f32 / height as f32,
    )
}

fn make_scene_4() -> Scene {
    let mut scene = Scene::new();

    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.48, 0.48, 0.48), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(-2.5, 0.0, -5.0),
        1.0,
        Material::new(Color::new(0.9, 0.15, 0.15), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(0.8, -1.0, -6.0),
        nalgebra_glm::Vec3::new(2.8, 1.0, -4.0),
        Material::new(Color::new(0.2, 0.4, 0.9), MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Cylinder::new(
        nalgebra_glm::Vec3::new(-0.2, -1.0, -4.5),
        nalgebra_glm::Vec3::new(-0.2,  1.2, -4.5),
        0.7,
        Material::new(Color::new(0.1, 0.8, 0.3), MaterialType::Diffuse),
    )));
    scene.set_sky_brightness(1.0);
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        1.0,
    ));
    scene
}

fn make_camera_4(width: usize, height: usize) -> Camera {
    Camera::new(
        nalgebra_glm::Vec3::new(-4.0, 3.0, 2.0),
        nalgebra_glm::Vec3::new(-0.5, -0.2, -6.5),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        45.0,
        width as f32 / height as f32,
    )
}
