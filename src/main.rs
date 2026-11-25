pub mod obj;
pub mod vec;

use clap::Parser;
use obj::Model;
use std::io::{self, Write};
use std::path::PathBuf;
use vec::{Vec2, Vec3};

/// The width of the terminal screen in characters.
const WIDTH: i32 = 151;
/// The height of the terminal screen in characters.
const HEIGHT: i32 = 45;

/// The characters to use for each lighting level.
const SHADING: &[u8] =
    " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$".as_bytes();

impl Vec3 {
    /// Project the point to 2D screenspace.
    pub fn project(&self, camera_distance: f32, scale: f32) -> Vec2 {
        let depth = self.z() + camera_distance;
        let factor = scale / depth;

        Vec2([
            ((WIDTH / 2) as f32 + self.x() * factor * 2f32),
            ((HEIGHT / 2) as f32 + self.y() * factor),
        ])
    }
}

/// Stores the screen as a buffer, allows rendering and drawing.
struct Buffer {
    pixels: [[char; WIDTH as usize]; HEIGHT as usize],
    depth: [[f32; WIDTH as usize]; HEIGHT as usize],
}

impl Buffer {
    /// Creates a new buffer filled with the given character.
    fn new(c: char) -> Self {
        Self {
            pixels: [[c; WIDTH as usize]; HEIGHT as usize],
            depth: [[f32::INFINITY; WIDTH as usize]; HEIGHT as usize],
        }
    }

    fn draw_triangle(
        &mut self,
        points: &[Vec2; 3],
        depths: &[f32; 3],
        intensities: &[f32; 3],
        render_settings: &RenderSettings,
    ) {
        // calculate the triangle's screen-space bounding box, clamp to screen
        let min_x = points
            .iter()
            .copied()
            .map(|p| p.x())
            .min_by(f32::total_cmp)
            .unwrap()
            .clamp(0.0, WIDTH as f32);
        let max_x = points
            .iter()
            .copied()
            .map(|p| p.x())
            .max_by(f32::total_cmp)
            .unwrap()
            .clamp(0.0, (WIDTH - 1) as f32);
        let min_y = points
            .iter()
            .copied()
            .map(|p| p.y())
            .min_by(f32::total_cmp)
            .unwrap()
            .clamp(0.0, HEIGHT as f32);
        let max_y = points
            .iter()
            .copied()
            .map(|p| p.y())
            .max_by(f32::total_cmp)
            .unwrap()
            .clamp(0.0, (HEIGHT - 1) as f32);

        // calculate the barycentric denominator
        let a = points[0];
        let b = points[1];
        let c = points[2];

        let d = (b.y() - c.y()) * (a.x() - c.x()) + (c.x() - b.x()) * (a.y() - c.y());
        if d.abs() < f32::EPSILON {
            return;
        }

        // precalculate reciprocal vertex depths.
        let inv_depths = [1.0 / depths[0], 1.0 / depths[1], 1.0 / depths[2]];

        // iterate over every pixel in the bounding box.
        for y in min_y.floor() as usize..=max_y.ceil() as usize {
            for x in min_x.floor() as usize..=max_x.ceil() as usize {
                // Calculate barycentric coordinates
                let (alpha, beta, gamma) =
                    Self::barycentric(Vec2([x as f32, y as f32]), a, b, c, d);

                // Check if pixel is in triangle
                if alpha < 0.0 || beta < 0.0 || gamma < 0.0 {
                    continue;
                }

                // interpolate stuff
                let intensity =
                    alpha * intensities[0] + beta * intensities[1] + gamma * intensities[2];

                let inv_depth =
                    alpha * inv_depths[0] + beta * inv_depths[1] + gamma * inv_depths[2];

                if inv_depth <= 0.0 {
                    continue;
                }

                let depth = 1.0 / inv_depth;

                // Perform depth test.
                if depth < self.depth[y][x] {
                    self.depth[y][x] = depth;
                    self.pixels[y][x] =
                        Self::brightness_to_char(intensity, render_settings.shading);
                }
            }
        }
    }

    /// Returns the alpha, beta, and gamma coordinates of the given point, note d is precalculated for whole triangle
    fn barycentric(p: Vec2, a: Vec2, b: Vec2, c: Vec2, denominator: f32) -> (f32, f32, f32) {
        let alpha =
            ((b.y() - c.y()) * (p.x() - c.x()) + (c.x() - b.x()) * (p.y() - c.y())) / denominator;

        let beta =
            ((c.y() - a.y()) * (p.x() - c.x()) + (a.x() - c.x()) * (p.y() - c.y())) / denominator;

        let gamma = 1.0 - alpha - beta;

        (alpha, beta, gamma)
    }

    /// gives the character to use given the brightness of a pixel
    fn brightness_to_char(intensity: f32, shading: &[u8]) -> char {
        let index = (intensity.clamp(0.0, 1.0) * (shading.len() - 1) as f32) as usize;

        shading[index] as char
    }

    /// Draws the model to the buffer with the given model rotations, and global scene light.
    fn render(
        &mut self,
        model: &Model,
        ax: f32,
        ay: f32,
        az: f32,
        render_settings: &RenderSettings,
    ) {
        self.clear(' ');

        let rotated: Vec<Vec3> = model
            .vertices
            .iter()
            .map(|v| v.rotate_x(ax).rotate_y(ay).rotate_z(az))
            .collect();

        let projected: Vec<Vec2> = rotated
            .iter()
            .map(|v| v.project(render_settings.camera_distance, render_settings.scale))
            .collect();

        // Draw each face
        for face in model.faces.iter() {
            if face.len() < 3 {
                continue;
            }

            // Calculate the face normal using the first three vertices.
            let a = &rotated[face[0]];
            let b = &rotated[face[1]];
            let c = &rotated[face[2]];

            let normal = b.sub(a).cross(&c.sub(a)).normalize();

            let intensity = 0.15 + 0.85 * normal.dot(&render_settings.light).max(0.0);

            // Triangulate using a triangle fan.
            for i in 1..face.len() - 1 {
                let indices = [face[0], face[i], face[i + 1]];

                let points = [
                    projected[indices[0]],
                    projected[indices[1]],
                    projected[indices[2]],
                ];

                let depths = [
                    rotated[indices[0]].z() + render_settings.camera_distance,
                    rotated[indices[1]].z() + render_settings.camera_distance,
                    rotated[indices[2]].z() + render_settings.camera_distance,
                ];

                let brightness = [intensity; 3];

                self.draw_triangle(&points, &depths, &brightness, &render_settings);
            }
        }
    }

    /// Writes the buffer to stdout.
    fn draw(&self) {
        let mut output = String::with_capacity((WIDTH as usize + 1) * HEIGHT as usize + 3);

        output.push_str("\x1B[H");

        for row in &self.pixels {
            for &ch in row {
                output.push(ch);
            }

            output.push('\n');
        }

        print!("{output}");
        io::stdout().flush().unwrap();
    }

    /// Clears the screen, replacing each character with c, and resetting the depth buffer.
    fn clear(&mut self, c: char) {
        for y in 0..HEIGHT as usize {
            for x in 0..WIDTH as usize {
                self.pixels[y][x] = c;
                self.depth[y][x] = f32::INFINITY;
            }
        }
    }
}

/// Sets up the terminal, enabling the necessary modes for drawing.
fn setup_terminal() {
    print!(
        "\x1B[?1049h\
         \x1B[?25l\
         \x1B[?7l\
         \x1B[2J\
         \x1B[H"
    );

    io::stdout().flush().unwrap();
}

#[derive(Parser)]
struct Args {
    /// Path to the model obj file
    #[arg(long, default_value = "models/cube.obj")]
    file: PathBuf,

    /// The apparent size of the model, used in projection.
    #[arg(long, default_value_t = 40.0)]
    scale: f32,

    /// The distance from the model on the Z axis.
    #[arg(long, default_value_t = 4.0)]
    camera_distance: f32,
}

struct RenderSettings<'a> {
    camera_distance: f32,
    scale: f32,
    light: Vec3,
    shading: &'a [u8],
}

fn main() {
    // Parse arguments
    let args = Args::parse();

    let model_path = args.file;
    let model = Model::parse_obj(model_path);

    setup_terminal();
    let mut buffer = Buffer::new(' ');

    // The global scene light
    let render_settings = RenderSettings {
        camera_distance: args.camera_distance,
        scale: args.scale,
        light: Vec3([1.0, 1.0, 1.0]).normalize(),
        shading: SHADING,
    };

    // The current rotation of the model along each axis.
    let mut ax = 0f32;
    let mut ay = 0f32;
    let mut az = 0f32;

    loop {
        // Render to the buffer, and then draw it.
        buffer.render(&model, ax, ay, az, &render_settings);
        buffer.draw();

        // Rotate the model
        ax += 0.03;
        ay += 0.04;
        az += 0.02;

        // Sleep to avoid overloading the CPU.
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
