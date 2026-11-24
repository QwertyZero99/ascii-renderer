use crate::vec::Vec3;

/// A renderable 3D model
pub struct Model {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[usize; 4]>,
}

/// Parse obj file to model
pub fn parse_obj(filename: String) -> Model {
    let contents = std::fs::read_to_string(filename).expect("failed to read obj file");

    let mut vertices = Vec::new();
    let mut faces = Vec::new();

    for line in contents.lines() {
        let mut parts = line.split_whitespace();

        match parts.next() {
            Some("v") => {
                let x = parts.next().unwrap().parse().unwrap();
                let y = parts.next().unwrap().parse().unwrap();
                let z = parts.next().unwrap().parse().unwrap();

                vertices.push(Vec3::new(x, y, z));
            }

            Some("f") => {
                let indices: Vec<usize> = parts
                    .map(|part| part.split('/').next().unwrap().parse::<usize>().unwrap() - 1)
                    .collect();

                assert_eq!(indices.len(), 4, "expected quad face");

                faces.push([indices[0], indices[1], indices[2], indices[3]]);
            }

            _ => {}
        }
    }

    Model { vertices, faces }
}
