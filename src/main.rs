mod vec;

use std::io::{self, Write};
use vec::{Vec2, Vec3};

/// The width of the terminal screen in characters.
const WIDTH: i32 = 151;
/// The height of the terminal screen in characters.
const HEIGHT: i32 = 45;

/// The apparent size of the cube, used in projection.
const SCALE: f32 = 40f32;
/// The distance from the cube on the Z axis.
const CAMERA_DISTANCE: f32 = 4f32;

/// The characters to use for each lighting level.
const SHADING: &[u8] =
    " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$".as_bytes();

impl Vec3 {
    /// Project the point to 2D screenspace.
    pub fn project(&self) -> Vec2 {
        let depth = self.z() + CAMERA_DISTANCE;
        let factor = SCALE / depth;

        Vec2([
            ((WIDTH / 2) as f32 + self.x() * factor * 2f32),
            ((HEIGHT / 2) as f32 + self.y() * factor),
        ])
    }
}

/// The vertices of an orthoganal cube.
#[rustfmt::skip]
const VERTICES: [Vec3; 8] = [
    Vec3([-1.0, -1.0, -1.0]),
    Vec3([ 1.0, -1.0, -1.0]),
    Vec3([ 1.0,  1.0, -1.0]),
    Vec3([-1.0,  1.0, -1.0]),

    Vec3([-1.0, -1.0,  1.0]),
    Vec3([ 1.0, -1.0,  1.0]),
    Vec3([ 1.0,  1.0,  1.0]),
    Vec3([-1.0,  1.0,  1.0]),
];

/// The edges of the cube's topology, describe which vertices connect.
#[rustfmt::skip]
const EDGES: [(usize, usize); 12] = [
    (0, 1), (1, 2), (2, 3), (3, 0),
    (4, 5), (5, 6), (6, 7), (7, 4),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

/// The faces of the cube's topology.
const FACES: [[usize; 4]; 6] = [
    [3, 2, 1, 0],
    [7, 6, 5, 4],
    [4, 5, 1, 0],
    [6, 7, 3, 2],
    [7, 4, 0, 3],
    [5, 6, 2, 1],
];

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

    fn draw_triangle(&mut self, points: &[Vec2; 3], depths: &[f32; 3], intensities: &[f32; 3]) {
        // 1. Calculate the triangle's screen-space bounding box, clamp to screen.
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

        // 3. Calculate the barycentric denominator.
        let a = points[0];
        let b = points[1];
        let c = points[2];

        let d = (b.y() - c.y()) * (a.x() - c.x()) + (c.x() - b.x()) * (a.y() - c.y());
        if d.abs() < f32::EPSILON {
            return;
        }

        // Precalculate reciprocal vertex depths.
        let inv_depths = [1.0 / depths[0], 1.0 / depths[1], 1.0 / depths[2]];

        // Iterate over every pixel in the bounding box.
        for y in min_y.floor() as usize..=max_y.ceil() as usize {
            for x in min_x.floor() as usize..=max_x.ceil() as usize {
                // Calculate barycentric coordinates.
                let (alpha, beta, gamma) =
                    Self::barycentric(Vec2([x as f32, y as f32]), a, b, c, d);

                // Check whether the pixel is inside the triangle.
                if alpha < 0.0 || beta < 0.0 || gamma < 0.0 {
                    continue;
                }

                // Interpolate brightness smoothly.
                let intensity =
                    alpha * intensities[0] + beta * intensities[1] + gamma * intensities[2];

                // Perspective-correct depth interpolation.
                let inv_depth =
                    alpha * inv_depths[0] + beta * inv_depths[1] + gamma * inv_depths[2];

                if inv_depth <= 0.0 {
                    continue;
                }

                let depth = 1.0 / inv_depth;

                // Perform depth test.
                if depth < self.depth[y][x] {
                    self.depth[y][x] = depth;
                    self.pixels[y][x] = Self::brightness_to_char(intensity);
                }
            }
        }
    }

    /// Returns the alpha, beta, and gamma coordinates of the given point
    fn barycentric(p: Vec2, a: Vec2, b: Vec2, c: Vec2, denominator: f32) -> (f32, f32, f32) {
        // Denominator is precalculated for the whole triangle.
        // let denominator = (b.y() - c.y()) * (a.x() - c.x()) + (c.x() - b.x()) * (a.y() - c.y());

        let alpha =
            ((b.y() - c.y()) * (p.x() - c.x()) + (c.x() - b.x()) * (p.y() - c.y())) / denominator;

        let beta =
            ((c.y() - a.y()) * (p.x() - c.x()) + (a.x() - c.x()) * (p.y() - c.y())) / denominator;

        let gamma = 1.0 - alpha - beta;

        (alpha, beta, gamma)
    }

    /// Gives the character to use given the brightness of a pixel.
    fn brightness_to_char(intensity: f32) -> char {
        let index = (intensity.clamp(0.0, 1.0) * (SHADING.len() - 1) as f32) as usize;

        SHADING[index] as char
    }

    /// Draws the cube to the buffer with the given cube rotations, and global scene light.
    fn render(&mut self, ax: f32, ay: f32, az: f32, light: &Vec3) {
        self.clear(' ');

        // Rotate each vertex.
        let rotated: [Vec3; 8] =
            std::array::from_fn(|i| VERTICES[i].rotate_x(ax).rotate_y(ay).rotate_z(az));

        // Project all rotated vertices.
        let projected: [Vec2; 8] = std::array::from_fn(|i| rotated[i].project());

        // Draw each face using a single normal and intensity.
        for face in FACES.iter() {
            let a = &rotated[face[0]];
            let b = &rotated[face[1]];
            let c = &rotated[face[2]];

            // Calculate the face normal.
            let normal = b.sub(a).cross(&c.sub(a)).normalize();

            // Calculate one brightness value for the entire face.
            let intensity = 0.15 + 0.85 * normal.dot(light).max(0.0);

            // First triangle: 0, 1, 2.
            let points_1 = [projected[face[0]], projected[face[1]], projected[face[2]]];

            let depth_1 = [
                rotated[face[0]].z() + CAMERA_DISTANCE,
                rotated[face[1]].z() + CAMERA_DISTANCE,
                rotated[face[2]].z() + CAMERA_DISTANCE,
            ];

            let brightness_1 = [intensity; 3];

            // Second triangle: 0, 2, 3.
            let points_2 = [projected[face[0]], projected[face[2]], projected[face[3]]];

            let depth_2 = [
                rotated[face[0]].z() + CAMERA_DISTANCE,
                rotated[face[2]].z() + CAMERA_DISTANCE,
                rotated[face[3]].z() + CAMERA_DISTANCE,
            ];

            let brightness_2 = [intensity; 3];

            // Rasterize both triangles.
            self.draw_triangle(&points_1, &depth_1, &brightness_1);
            self.draw_triangle(&points_2, &depth_2, &brightness_2);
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

fn main() {
    setup_terminal();
    let mut buffer = Buffer::new(' ');

    // The global scene light
    let light = Vec3([0.0, 0.0, -1.0]).normalize();

    // The current rotation of the cube along each axis.
    let mut ax = 0f32;
    let mut ay = 0f32;
    let mut az = 0f32;

    loop {
        // Render to the buffer, and then draw it.
        buffer.render(ax, ay, az, &light);
        buffer.draw();

        // Rotate the cube
        ax += 0.03;
        ay += 0.04;
        az += 0.02;

        // Sleep to avoid overloading the CPU.
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
