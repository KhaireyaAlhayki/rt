mod camera;
mod color;
mod light;
mod materials;
mod objects;
mod ray;
mod scene;

use camera::Camera;
use color::Color;
use light::{Light, LightType};
use materials::{Material, MaterialType};
use objects::{Cube, Cylinder, Plane, Sphere};
use scene::Scene;
use image::{ImageBuffer, Rgb};
use std::env;
use std::io;
use std::time::Instant;
use rand::Rng;

fn main() -> std::io::Result<()> {
    let start_time = Instant::now();

    // CLI mode:
    // cargo run --release -- <scene_id:1-4> [width] [height] [samples] [max_depth] [output.png]
    let args: Vec<String> = env::args().skip(1).collect();
    if !args.is_empty() {
        let use_reflections = args.iter().any(|a| a == "-r" || a == "--reflections");
        let positional: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();

        let scene_id: usize = positional.get(0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing scene_id"))?.
            parse::<usize>()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid scene_id"))?;
        let width: usize  = positional.get(1).and_then(|v| v.parse().ok()).unwrap_or(800);
        let height: usize = positional.get(2).and_then(|v| v.parse().ok()).unwrap_or(600);
        let samples_per_pixel: usize = positional.get(3).and_then(|v| v.parse().ok()).unwrap_or(100);
        let max_depth: usize = positional.get(4).and_then(|v| v.parse().ok()).unwrap_or(50);
        let default_name = format!("scene{}.png", scene_id);
        let output_file: &str = positional.get(5).map(|s| s.as_str()).unwrap_or(&default_name);

        render_scene_cli(scene_id, width, height, samples_per_pixel, max_depth, output_file, use_reflections)?
    } else {
        // Default mode: render all scenes
        let width = 800;
        let height = 600;
        let samples_per_pixel = 100;
        let max_depth = 50;

        render_scene_1(width, height, samples_per_pixel, max_depth, "scene1.png")?;
        render_scene_2(width, height, samples_per_pixel, max_depth, "scene2.png")?;
        render_scene_3(width, height, samples_per_pixel, max_depth, "scene3.png")?;
        render_scene_4(width, height, samples_per_pixel, max_depth, "scene4.png")?;
        render_scene_5(width, height, samples_per_pixel, max_depth, "scene5.png")?;
    }

    let duration = start_time.elapsed();
    eprintln!("Total rendering time: {:?}", duration);

    Ok(())
}


fn render_scene_cli(
    scene_id: usize,
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    output_file: &str,
    use_reflections: bool,
) -> io::Result<()> {
    let (mut scene, camera, label) = match scene_id {
        1 => (make_scene_1(), make_camera_1(width, height), "Scene 1: Single Sphere"),
        2 => (make_scene_2(), make_camera_2(width, height), "Scene 2: Plane and Cube"),
        3 => (make_scene_3(), make_camera_3(width, height), "Scene 3: All objects"),
        4 => (make_scene_4(), make_camera_4(width, height), "Scene 4: All objects, alternate view"),
        5 => (make_scene_5(), make_camera_5(width, height), "Scene 5: Sphere field"),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "scene_id must be 1..=5")),
    };
    scene.reflections_enabled = use_reflections;
    if use_reflections {
        eprintln!("Rendering {} (reflections ON)...", label);
    } else {
        eprintln!("Rendering {} (diffuse only — pass -r to enable reflections/glass)...", label);
    }
    render_scene(&scene, &camera, width, height, samples, max_depth, true, output_file)?;
    Ok(())
}

fn render_scene_1(
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    filename: &str,
) -> std::io::Result<()> {
    eprintln!("Rendering Scene 1: Single Sphere...");
    let scene = make_scene_1();
    let camera = make_camera_1(width, height);
    render_scene(&scene, &camera, width, height, samples, max_depth, true, filename)?;
    Ok(())
}

fn make_scene_1() -> Scene {
    let mut scene = Scene::new();

    // Ground plane
    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.45, 0.45, 0.45), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    // One large diffuse sphere, centered
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(0.0, 0.0, -4.0),
        1.0,
        Material::new(Color::new(0.9, 0.15, 0.15), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    scene.set_sky_brightness(1.0);

    // Key point light: upper-right-front, casts clear shadows
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        LightType::Point,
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

fn render_scene_5(
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    filename: &str,
) -> std::io::Result<()> {
    eprintln!("Rendering Scene 5: Sphere field...");
    let scene = make_scene_5();
    let camera = make_camera_5(width, height);
    render_scene(&scene, &camera, width, height, samples, max_depth, true, filename)?;
    Ok(())
}

fn make_scene_5() -> Scene {
    let mut scene = Scene::new();
    let mut rng = rand::thread_rng();

    // Large ground sphere
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(0.0, -1000.0, 0.0),
        1000.0,
        Material::new(Color::new(0.48, 0.48, 0.48), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    // Many small random spheres
    for a in -11..11_i32 {
        for b in -11..11_i32 {
            let cx = a as f32 + 0.9 * rng.gen::<f32>();
            let cz = b as f32 + 0.9 * rng.gen::<f32>();
            let center = nalgebra_glm::Vec3::new(cx, 0.2, cz);

            if (center - nalgebra_glm::Vec3::new(4.0, 0.2, 0.0)).magnitude() <= 0.9 { continue; }
            if (center - nalgebra_glm::Vec3::new(0.0, 0.2, 0.0)).magnitude() <= 0.9 { continue; }
            if (center - nalgebra_glm::Vec3::new(-4.0, 0.2, 0.0)).magnitude() <= 0.9 { continue; }

            let mat_roll: f32 = rng.gen();
            let material = if mat_roll < 0.60 {
                let r = rng.gen::<f32>() * rng.gen::<f32>();
                let g = rng.gen::<f32>() * rng.gen::<f32>();
                let b_val = rng.gen::<f32>() * rng.gen::<f32>();
                Material::new(Color::new(r, g, b_val), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse)
            } else if mat_roll < 0.82 {
                let r = 0.5 + 0.5 * rng.gen::<f32>();
                let g = 0.5 + 0.5 * rng.gen::<f32>();
                let b_val = 0.5 + 0.5 * rng.gen::<f32>();
                let fuzz = 0.4 * rng.gen::<f32>();
                Material::new(Color::new(r, g, b_val), 0.0, 1.0, 0.0, 0.0, MaterialType::Reflective)
                    .with_fuzz(fuzz)
            } else {
                Material::new(Color::white(), 0.0, 1.0, 0.0, 0.0, MaterialType::Refractive)
            };

            scene.add_object(Box::new(Sphere::new(center, 0.2, material)));
        }
    }

    // 3 large hero spheres
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        1.0,
        Material::new(Color::white(), 0.0, 1.0, 0.0, 0.0, MaterialType::Refractive),
    )));
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(-4.0, 1.0, 0.0),
        1.0,
        Material::new(Color::new(0.4, 0.2, 0.1), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(4.0, 1.0, 0.0),
        1.0,
        Material::new(Color::new(0.7, 0.6, 0.5), 0.0, 1.0, 0.0, 0.0, MaterialType::Reflective)
            .with_fuzz(0.0),
    )));

    // Key point light
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        LightType::Point,
        1.0,
    ));

    scene
}

fn make_camera_5(width: usize, height: usize) -> Camera {
    Camera::new(
        nalgebra_glm::Vec3::new(13.0, 2.0, 3.0),
        nalgebra_glm::Vec3::new(0.0, 0.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        20.0,
        width as f32 / height as f32,
    )
}

fn render_scene_2(
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    filename: &str,
) -> std::io::Result<()> {
    eprintln!("Rendering Scene 2: Plane and Cube (lower brightness)...");
    let scene = make_scene_2();
    let camera = make_camera_2(width, height);
    render_scene(&scene, &camera, width, height, samples, max_depth, true, filename)?;
    Ok(())
}

fn make_scene_2() -> Scene {
    let mut scene = Scene::new();

    // Gray horizontal ground plane
    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.48, 0.48, 0.48), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    // Blue cube on the left
    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(-2.2, -1.0, -6.0),
        nalgebra_glm::Vec3::new(-0.2, 1.0, -4.0),
        Material::new(Color::new(0.15, 0.35, 0.85), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    // Flat panel on the right — thin in X, extends in Z → appears edge-on from camera
    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(1.5, -1.0, -6.6),
        nalgebra_glm::Vec3::new(1.62, 1.5, -3.4),
        Material::new(Color::new(0.65, 0.2, 0.85), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    scene.set_sky_brightness(0.45);

    // Key point light — lower intensity than scene 1 to produce visibly darker image
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        LightType::Point,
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

fn render_scene_3(
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    filename: &str,
) -> std::io::Result<()> {
    eprintln!("Rendering Scene 3: All objects...");
    let scene = make_scene_3();
    let camera = make_camera_3(width, height);
    render_scene(&scene, &camera, width, height, samples, max_depth, true, filename)?;
    Ok(())
}

fn make_scene_3() -> Scene {
    let mut scene = Scene::new();

    // Ground plane
    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.48, 0.48, 0.48), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    // Red diffuse sphere (left)
    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(-2.5, 0.0, -5.0),
        1.0,
        Material::new(Color::new(0.9, 0.15, 0.15), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    // Blue metal cube (right)
    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(0.8, -1.0, -6.0),
        nalgebra_glm::Vec3::new(2.8, 1.0, -4.0),
        Material::new(Color::new(0.2, 0.4, 0.9), 0.0, 1.0, 0.0, 0.0, MaterialType::Reflective)
            .with_fuzz(0.08),
    )));

    // Green diffuse cylinder (centre)
    scene.add_object(Box::new(Cylinder::new(
        nalgebra_glm::Vec3::new(-0.2, -1.0, -4.5),
        nalgebra_glm::Vec3::new(-0.2,  1.2, -4.5),
        0.7,
        Material::new(Color::new(0.1, 0.8, 0.3), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    scene.set_sky_brightness(1.0);

    // Key point light
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        LightType::Point,
        1.0,
    ));

    scene
}

fn make_camera_3(width: usize, height: usize) -> Camera {
    Camera::new(
        nalgebra_glm::Vec3::new(0.0, 1.8, 3.5),
        //nalgebra_glm::Vec3::new(0.0, 1.8, 3.5),

        nalgebra_glm::Vec3::new(-0.2, -0.2, -4.5),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        50.0,
        width as f32 / height as f32,
    )
}

fn render_scene_4(
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    filename: &str,
) -> std::io::Result<()> {
    eprintln!("Rendering Scene 4: All objects from different perspective...");
    let scene = make_scene_4();
    let camera = make_camera_4(width, height);
    render_scene(&scene, &camera, width, height, samples, max_depth, true, filename)?;
    Ok(())
}

fn make_scene_4() -> Scene {
    let mut scene = Scene::new();

    // Same objects as scene 3 — viewed from a side-high angle
    scene.add_object(Box::new(Plane::new(
        nalgebra_glm::Vec3::new(0.0, -1.0, 0.0),
        nalgebra_glm::Vec3::new(0.0, 1.0, 0.0),
        Material::new(Color::new(0.48, 0.48, 0.48), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    scene.add_object(Box::new(Sphere::new(
        nalgebra_glm::Vec3::new(-2.5, 0.0, -5.0),
        1.0,
        Material::new(Color::new(0.9, 0.15, 0.15), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    scene.add_object(Box::new(Cube::new(
        nalgebra_glm::Vec3::new(0.8, -1.0, -6.0),
        nalgebra_glm::Vec3::new(2.8, 1.0, -4.0),
        Material::new(Color::new(0.2, 0.4, 0.9), 0.0, 1.0, 0.0, 0.0, MaterialType::Reflective)
            .with_fuzz(0.08),
    )));

    scene.add_object(Box::new(Cylinder::new(
        nalgebra_glm::Vec3::new(-0.2, -1.0, -4.5),
        nalgebra_glm::Vec3::new(-0.2,  1.2, -4.5),
        0.7,
        Material::new(Color::new(0.1, 0.8, 0.3), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse),
    )));

    scene.set_sky_brightness(1.0);

    // Key point light (same as scene 3 — different camera, same scene)
    scene.add_light(Light::new(
        nalgebra_glm::Vec3::new(5.0, 8.0, 2.0),
        Color::white(),
        LightType::Point,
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

fn render_scene(
    scene: &Scene,
    camera: &Camera,
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    show_progress: bool,
    output_png: &str,
) -> io::Result<()> {
    // Render into a flat pixel buffer (top-to-bottom, left-to-right)
    let mut pixels: Vec<[u8; 3]> = Vec::with_capacity(width * height);

    for j in (0..height).rev() {
        for i in 0..width {
            let mut color = Color::new(0.0, 0.0, 0.0);

            for _ in 0..samples {
                let u = (i as f32 + rand::random::<f32>()) / width as f32;
                let v = (j as f32 + rand::random::<f32>()) / height as f32;
                let ray = camera.get_ray(u, v);
                color = color + scene.trace_ray(&ray, max_depth);
            }

            color = color / samples as f32;

            // Gamma correction (approximate sRGB)
            color = Color::new(color.r.sqrt(), color.g.sqrt(), color.b.sqrt());

            let r = (color.r.clamp(0.0, 1.0) * 255.0) as u8;
            let g = (color.g.clamp(0.0, 1.0) * 255.0) as u8;
            let b = (color.b.clamp(0.0, 1.0) * 255.0) as u8;

            pixels.push([r, g, b]);
        }

        if show_progress && j % 50 == 0 {
            eprintln!("Progress: {}%", (height - j) * 100 / height);
        }
    }

    // Step 1: write PPM (P6 binary format)
    let ppm_path = if output_png.ends_with(".png") {
        output_png.replace(".png", ".ppm")
    } else {
        format!("{}.ppm", output_png)
    };
    let header = format!("P6\n{} {}\n255\n", width, height);
    let mut ppm_bytes: Vec<u8> = header.into_bytes();
    for px in &pixels {
        ppm_bytes.extend_from_slice(px);
    }
    std::fs::write(&ppm_path, &ppm_bytes)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    eprintln!("Saved PPM: {}", ppm_path);

    // Step 2: convert the same pixel data to PNG
    let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(width as u32, height as u32);
    for (idx, px) in pixels.iter().enumerate() {
        let row = (idx / width) as u32;
        let col = (idx % width) as u32;
        img.put_pixel(col, row, Rgb(*px));
    }
    img.save(output_png)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    eprintln!("Saved PNG: {}", output_png);

    Ok(())
}