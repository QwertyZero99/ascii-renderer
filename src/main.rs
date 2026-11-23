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
const SHADING: &[u8] = b" .:-=+*#%@";

impl Vec3 {
    /// Project the point to 2D screenspace.
    pub fn project(&self) -> Vec2 {
        let depth = self.z() + CAMERA_DISTANCE;
        let factor = SCALE / depth;

        Vec2([
            ((WIDTH / 2) as f32 + self.x() * factor * 2f32) as i32,
            ((HEIGHT / 2) as f32 + self.y() * factor) as i32,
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
    [0, 1, 2, 3],
    [4, 5, 6, 7],
    [0, 1, 5, 4],
    [2, 3, 7, 6],
    [0, 3, 7, 4],
    [1, 2, 6, 5],
];

/// Stores the screen as a buffer, allows rendering and drawing.
struct Buffer([[char; WIDTH as usize]; HEIGHT as usize]);

impl Buffer {
    /// Creates a new buffer filled with the given character.
    fn new(c: char) -> Self {
        Self([[c; WIDTH as usize]; HEIGHT as usize])
    }

    /// Sets the character at loc to c.
    fn set_char(&mut self, loc: Vec2, c: char) {
        self.0[loc.y() as usize][loc.x() as usize] = c;
    }

    /// Draws a line using bresenham's.
    fn draw_line(&mut self, start: Vec2, end: Vec2, c: char) {
        // The overall needed change.
        let dx = (end.x() - start.x()).abs();
        let dy = (end.y() - start.y()).abs();

        // The amount to increment by.
        let change_x = if start.x() < end.x() { 1 } else { -1 };
        let change_y = if start.y() < end.y() { 1 } else { -1 };

        let mut err = dx - dy;

        // The current x and y coordinates of the drawing point.
        let mut x = start.x();
        let mut y = start.y();

        loop {
            if 0 <= x && x < WIDTH && 0 <= y && y < HEIGHT {
                self.set_char(Vec2([x, y]), c);
            }

            if x == end.x() && y == end.y() {
                break;
            }

            let e2 = 2 * err;

            if e2 > -dy {
                err -= dy;
                x += change_x;
            }

            if e2 < dx {
                err += dx;
                y += change_y;
            }
        }
    }

    /// Draws the cube to the buffer with the given cube rotations.
    fn render(&mut self, ax: f32, ay: f32, az: f32) {
        self.clear(' ');

        // Rotate each vertex
        let rotated: Vec<Vec3> = VERTICES
            .iter()
            .map(|v| v.rotate_x(ax).rotate_y(ay).rotate_z(az))
            .collect();

        // Project all rotated vertices
        let projected: Vec<Vec2> = rotated.iter().map(|v| v.project()).collect();

        // Draw all edges
        for &(start, end) in EDGES.iter() {
            self.draw_line(projected[start].clone(), projected[end].clone(), '#');
        }
    }

    /// Writes the buffer to stdout.
    fn draw(&self) {
        clear_screen();
        for row in self.0.iter() {
            for ch in row.iter() {
                print!("{}", ch);
            }
            print!("\n");
        }
    }

    /// Clears the screen, replacing each character with c.
    fn clear(&mut self, c: char) {
        for y in 0..HEIGHT as usize {
            for x in 0..WIDTH as usize {
                self.0[y][x] = c;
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

/// Clears the terminal.
fn clear_screen() {
    print!("\x1B[H");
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
        buffer.render(ax, ay, az);
        buffer.draw();

        // Rotate the cube
        ax += 0.03;
        ay += 0.04;
        az += 0.02;

        // Sleep to avoid overloading the CPU.
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
