/// A point in 3D space.
#[derive(Copy, Clone)]
pub struct Vec3(pub [f32; 3]);

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z])
    }
    /// The x component of the vector.
    pub fn x(&self) -> f32 {
        self.0[0]
    }

    /// The y component of the vector.
    pub fn y(&self) -> f32 {
        self.0[1]
    }

    /// The z component of the vector.
    pub fn z(&self) -> f32 {
        self.0[2]
    }

    /// The dot product of self and other.
    pub fn dot(&self, other: &Vec3) -> f32 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z()
    }
    /// The cross product of self and other.
    pub fn cross(&self, other: &Vec3) -> Vec3 {
        Vec3([
            self.y() * other.z() - self.z() * other.y(),
            self.z() * other.x() - other.x() * self.z(),
            self.x() * other.y() - self.y() * other.x(),
        ])
    }

    // Normalize the vector to a magnitude of 1.
    pub fn normalize(&self) -> Vec3 {
        let mag = (self.x() * self.x() + self.y() * self.y() + self.z() * self.z()).sqrt();
        Vec3([self.x() / mag, self.y() / mag, self.z() / mag])
    }

    // Subtract other from self.
    pub fn sub(&self, other: &Vec3) -> Vec3 {
        Vec3([
            self.x() - other.x(),
            self.y() - other.y(),
            self.z() - other.z(),
        ])
    }

    // Add self to other.
    pub fn add(&self, other: &Vec3) -> Vec3 {
        Vec3([
            self.x() + other.x(),
            self.y() + other.y(),
            self.z() + other.z(),
        ])
    }

    // Scale each coordinate by a uniform value.
    pub fn scale(&self, factor: f32) -> Vec3 {
        Vec3([self.x() * factor, self.y() * factor, self.z() * factor])
    }

    /// Rotate the point around the x axis.
    pub fn rotate_x(&self, angle: f32) -> Vec3 {
        let cos = angle.cos();
        let sin = angle.sin();

        Vec3([
            self.x(),
            self.y() * cos - self.z() * sin,
            self.y() * sin + self.z() * cos,
        ])
    }

    /// Rotate the point around the y axis.
    pub fn rotate_y(&self, angle: f32) -> Vec3 {
        let cos = angle.cos();
        let sin = angle.sin();

        Vec3([
            self.x() * cos + self.z() * sin,
            self.y(),
            -self.x() * sin + self.z() * cos,
        ])
    }

    /// Rotate the point around the z axis.
    pub fn rotate_z(&self, angle: f32) -> Vec3 {
        let cos = angle.cos();
        let sin = angle.sin();

        Vec3([
            self.x() * cos - self.y() * sin,
            self.x() * sin + self.y() * cos,
            self.z(),
        ])
    }
}

/// A 2D point in screenspace.
#[derive(Copy, Clone)]
pub struct Vec2(pub [f32; 2]);

impl Vec2 {
    /// The x component of the vector.
    pub fn x(&self) -> f32 {
        self.0[0]
    }

    /// The y component of the vector.
    pub fn y(&self) -> f32 {
        self.0[1]
    }
}
