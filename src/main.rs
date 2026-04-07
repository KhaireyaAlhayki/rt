mod camera;
mod color;
mod light;
mod materials;
mod objects;
mod ray;
mod renderer;
mod scene;
mod scenes;

use scenes::{render_scene_1, render_scene_2, render_scene_3, render_scene_4, render_scene_cli};
use std::env;
use std::io;
use std::time::Instant;

fn main() -> std::io::Result<()> {
    let start_time = Instant::now();

    let args: Vec<String> = env::args().skip(1).collect();
    if !args.is_empty() {
        let scene_id: usize = args.get(0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing scene_id"))?
            .parse::<usize>()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid scene_id"))?;
        let width: usize  = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(800);
        let height: usize = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(600);
        let samples: usize = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(100);
        let max_depth: usize = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(50);
        let default_name = format!("scene{}.png", scene_id);
        let output_file: &str = args.get(5).map(|s| s.as_str()).unwrap_or(&default_name);

        render_scene_cli(scene_id, width, height, samples, max_depth, output_file)?;
    } else {
        let width = 800;
        let height = 600;
        let samples = 100;
        let max_depth = 50;

        render_scene_1(width, height, samples, max_depth, "scene1.png")?;
        render_scene_2(width, height, samples, max_depth, "scene2.png")?;
        render_scene_3(width, height, samples, max_depth, "scene3.png")?;
        render_scene_4(width, height, samples, max_depth, "scene4.png")?;
    }

    eprintln!("Total rendering time: {:?}", start_time.elapsed());
    Ok(())
}


