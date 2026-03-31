# Ray Tracer in Rust

A simple ray tracer implementation in Rust that can render spheres, cubes, planes, and cylinders with lighting and shadows.

## Features

- **Geometric Objects**: Spheres, cubes, planes, and cylinders
- **Lighting**: Multiple light sources with ambient, diffuse, and specular lighting
- **Shadows**: Accurate shadow calculations
- **Anti-aliasing**: Multi-sampling for smoother edges
- **Camera**: Adjustable position and direction
- **Reflection**: Optional reflective surfaces

## Requirements

- Rust 1.70 or later
- Cargo package manager

## Installation

```bash
git clone <repository-url>
cd rt
cargo build --release