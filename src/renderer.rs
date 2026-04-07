use crate::camera::Camera;
use crate::color::Color;
use crate::scene::Scene;
// use image::{ImageBuffer, Rgb};
use std::io;

pub fn render_scene(
    scene: &Scene,
    camera: &Camera,
    width: usize,
    height: usize,
    samples: usize,
    max_depth: usize,
    show_progress: bool,
    output_png: &str,
) -> io::Result<()> {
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

            color = color / samples as f32; //averaging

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

    // // Write PNG
    // let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(width as u32, height as u32);
    // for (idx, px) in pixels.iter().enumerate() {
    //     let row = (idx / width) as u32;
    //     let col = (idx % width) as u32;
    //     img.put_pixel(col, row, Rgb(*px));
    // }
    // img.save(output_png)
    //     .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
    // eprintln!("Saved PNG: {}", output_png);

    Ok(())
}
