# Ray Tracer in Rust

Renders spheres, cubes, planes, and cylinders with point lighting and shadows. Output is saved as both `.ppm` and `.png`.

## Build

```bash
cargo build --release
```

## Run

```bash
# Render all 5 scenes
.\target\release\rt.exe

# Render one scene: scene_id  width  height  samples  max_depth  output.png
.\target\release\rt.exe 4 800 600 80 40 scene4.png
```

| Parameter | What it does | Default |
|-----------|-------------|---------|
| `scene_id` | Scene number `1`–`5` | — |
| `width` / `height` | Resolution in pixels | `800` / `600` |
| `samples` | Higher = smoother edges, slower render | `100` |
| `max_depth` | Max ray bounces | `50` |
| `output.png` | Output filename (`.ppm` written automatically too) | `scene<id>.png` |
| `-r` | Enable reflections/refractions | off |

## Scenes

| ID | Contents |
|----|----------|
| `1` | Sphere on a ground plane |
| `2` | Plane + cubes, dimmer sky (`0.72`) |
| `3` | One of every object (sphere, cube, cylinder, plane) |
| `4` | Same as scene 3, different camera angle |
| `5` | Large sphere field |

## Camera — `src/main.rs` → `make_camera_X()`

```rust
Camera::new(
    Vec3(0.0, 1.8,  3.5),   // lookfrom — where the camera sits (X=right, Y=up, Z=toward you)
    Vec3(-0.2, -0.2, -4.5), // lookat   — point the camera aims at
    Vec3(0.0, 1.0,  0.0),   // vup      — keep as-is
    50.0,                    // vfov     — field of view in degrees (lower = zoomed in)
    aspect_ratio,
)
```

## Brightness & Light — `src/main.rs` → `make_scene_X()`

```rust
scene.set_sky_brightness(1.0);  // 0.0 = black  →  1.0 = full daylight

scene.add_light(Light::new(
    Vec3(5.0, 8.0, 2.0),  // light position — move this to shift shadow direction
    Color::white(),
    LightType::Point,
    1.0,                   // intensity — higher = more contrast, deeper shadows
));
```

## Adding Objects — `src/main.rs` → `make_scene_X()`

```rust
// Sphere: center, radius, material
Sphere::new(Vec3(0.0, 0.0, -4.0), 1.0, material)

// Plane: point on plane, normal direction, material
Plane::new(Vec3(0.0, -1.0, 0.0), Vec3(0.0, 1.0, 0.0), material)

// Cube: min corner, max corner, material
Cube::new(Vec3(-1.0, -1.0, -5.0), Vec3(1.0, 1.0, -3.0), material)

// Cylinder: bottom center, top center, radius, material
Cylinder::new(Vec3(0.0, -1.0, -4.5), Vec3(0.0, 1.2, -4.5), 0.7, material)

// Material
Material::new(Color::new(0.8, 0.25, 0.2), 0.0, 1.0, 0.0, 0.0, MaterialType::Diffuse)
//                        R     G     B                        ^ Diffuse | Reflective | Refractive
```