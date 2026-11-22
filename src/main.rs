const WIDTH: i32 = 80;
const HEIGHT: i32 = 30;

const SCALE: f32 = 12f32;
const CAMERA_DISTANCE: f32 = 4f32;

struct Vec3([f32; 3]);

impl Vec3 {
    fn x(&self) -> f32 {
        self.0[0]
    }

    fn y(&self) -> f32 {
        self.0[1]
    }

    fn z(&self) -> f32 {
        self.0[2]
    }

    fn rotate_x(&self, angle: f32) -> Vec3 {
        let cos = angle.cos();
        let sin = angle.sin();

        Vec3([
            self.x(),
            self.y() * cos + self.z() * sin,
            self.y() * sin + self.z() * cos,
        ])
    }

    fn rotate_y(&self, angle: f32) -> Vec3 {
        let cos = angle.cos();
        let sin = angle.sin();

        Vec3([
            self.x() * cos + self.z() * sin,
            self.y(),
            -self.z() * sin + self.z() * cos,
        ])
    }

    fn rotate_z(&self, angle: f32) -> Vec3 {
        let cos = angle.cos();
        let sin = angle.sin();

        Vec3([
            self.x() * cos + self.y() * sin,
            self.x() * sin + self.y() * cos,
            self.z(),
        ])
    }

    fn project(&self) -> Vec2 {
        let depth = self.z() + CAMERA_DISTANCE;
        let factor = SCALE / depth;

        Vec2([
            ((WIDTH / 2) as f32 + self.x() * factor * 2f32) as i32,
            ((HEIGHT / 2) as f32 + self.y() * factor) as i32,
        ])
    }
}

struct Vec2([i32; 2]);

impl Vec2 {
    fn x(&self) -> i32 {
        self.0[0]
    }

    fn y(&self) -> i32 {
        self.0[1]
    }
}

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

#[rustfmt::skip]
const EDGES: [(usize, usize); 12] = [
    (0, 1), (1, 2), (2, 3), (3, 0),
    (4, 5), (5, 6), (6, 7), (7, 4),
    (0, 4), (1, 5), (2, 6), (3, 7),
];

struct Buffer([[char; WIDTH as usize]; HEIGHT as usize]);

impl Buffer {
    fn new(c: char) -> Self {
        Self([[c; WIDTH as usize]; HEIGHT as usize])
    }

    fn set_char(&mut self, loc: Vec2, c: char) {
        self.0[loc.x() as usize][loc.y() as usize] = c;
    }

    fn draw_line(&mut self, start: Vec2, end: Vec2, c: char) {
        let dx = (end.x() - start.x()).abs();
        let dy = (end.y() - start.y()).abs();

        let change_x = if start.x() < end.x() { 1 } else { -1 };
        let change_y = if start.y() < end.y() { 1 } else { -1 };

        let mut err = dx - dy;

        let mut x = start.x();
        let mut y = start.y();

        loop {
            if 0 <= x && x < WIDTH && 0 <= y && y <= HEIGHT {
                self.set_char(Vec2([start.y(), end.x()]), c);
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
    fn render(&mut self) {}
    fn draw(&self) {
        clear_screen();
    }

    fn clear(&mut self) {
        for _ in 0..WIDTH {
            for _ in 0..HEIGHT {}
        }
    }
}

fn clear_screen() {
    print!("\033[H\033[J");
}

fn main() {
    let mut buffer = Buffer::new(' ');

    let mut ax = 0f32;
    let mut ay = 0f32;
    let mut az = 0f32;

    loop {
        buffer.render();
        buffer.draw();
        ax += 0.03;
        ay += 0.04;
        az += 0.02;
    }
}
