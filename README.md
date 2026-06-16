# Ray Tracer

A small, educational ray tracer written in Rust. This project implements basic ray
tracing features — spheres, planes, cubes, cylinders, simple materials and lighting —
to render scenes to `.ppm` and `.png` images. It's intended as a compact learning
project and a foundation for experimenting with materials, cameras, and lighting.

## Build & Run

```bash
cargo build --release

# render all scenes
.\target\release\rt.exe

# render one scene
.\target\release\rt.exe <scene_id> <width> <height> <samples> <max_depth> <output.png>
.\target\release\rt.exe 4 800 600 40 10 scene4.png
```

Outputs both `.ppm` and `.png`.

## Scenes

| ID | Contents |
|----|----------|
| 1 | Sphere |
| 2 | Plane + cube, lower brightness |
| 3 | All objects (sphere, cube, cylinder, plane) |
| 4 | Same as 3, different camera angle |
| 5 | Sphere field |

## Change Camera — `src/main.rs` → `make_camera_X()`

```rust
Camera::new(
    Vec3(0.0, 1.8, 3.5),    // camera position: X=right/left  Y=up/down  Z=near/far
    Vec3(-0.2, -0.2, -4.5), // what the camera looks at — aim this at your objects
    Vec3(0.0, 1.0, 0.0),    // keep as-is
    50.0,                    // zoom: lower = zoomed in, higher = wide angle
    aspect_ratio,
)
```

## Change Light — `src/main.rs` → `make_scene_X()`

```rust
scene.set_sky_brightness(1.0); // 0.0 = dark sky, 1.0 = bright sky

scene.add_light(Light::new(
    Vec3(5.0, 8.0, 2.0), // light position — same axes as camera
    Color::white(),
    LightType::Point,
    1.0,                  // intensity: 0.5 = dim, 1.0 = normal, 2.0 = bright
));
```