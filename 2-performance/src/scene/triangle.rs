use crate::scene::material::Material;
use crate::scene::scene::Mesh;
use crate::scene::texturecoordinate::TextureCoordinate;
use crate::util::vector::Vector;
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::sync::Arc;

/// A triangle is a part of a mesh, holding the locations of vertices, normals, and texture coordinates.
///
/// WARNING: The fields a, b, and c are private by design. They represent locations in the mesh's data arrays.
/// They should never be used directly. To get a Triangle's vertices, use `.a()`, `.b()`, and `.c()`.
#[derive(Clone)]
pub struct Triangle {
    pub(super) a: usize,
    pub(super) b: usize,
    pub(super) c: usize,

    pub mesh: Arc<Mesh>,
}

impl Debug for Triangle {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Triangle {{a: {:?}, b: {:?}, c: {:?}}}",
            self.a(),
            self.b(),
            self.c()
        )
    }
}

impl Triangle {
    pub fn new(a: usize, b: usize, c: usize, mesh: Arc<Mesh>) -> Self {
        Self { a, b, c, mesh }
    }

    pub fn a(&self) -> Vector {
        self.mesh
            .vertices
            .get(self.a)
            .cloned()
            .expect("Invalid index for vertex a")
    }

    pub fn b(&self) -> Vector {
        self.mesh
            .vertices
            .get(self.b)
            .cloned()
            .expect("Invalid index for vertex b")
    }

    pub fn c(&self) -> Vector {
        self.mesh
            .vertices
            .get(self.c)
            .cloned()
            .expect("Invalid index for vertex c")
    }

    pub fn material(&self) -> Arc<Material> {
        self.mesh.material.clone()
    }

    pub fn normal(&self) -> Vector {
        let vertex_a = self.a();
        let vertex_c = self.c();
        let edge1 = vertex_c - vertex_a;
        let edge2 = vertex_c - self.b();

        edge1.cross(edge2).unit()
    }

    pub fn texture_a(&self) -> TextureCoordinate {
        self.mesh
            .texcoords
            .get(self.a)
            .cloned()
            .expect("Invalid index for texture a")
    }

    pub fn texture_b(&self) -> TextureCoordinate {
        self.mesh
            .texcoords
            .get(self.b)
            .cloned()
            .expect("Invalid index for texture b")
    }

    pub fn texture_c(&self) -> TextureCoordinate {
        self.mesh
            .texcoords
            .get(self.c)
            .cloned()
            .expect("Invalid index for texture c")
    }

    pub fn area(&self) -> f64 {
        // Precompute vertices to avoid redundant calls
        let vertex_a = self.a();
        let vertex_b = self.b();
        let vertex_c = self.c();

        let side1 = (vertex_c - vertex_a).length();
        let side2 = (vertex_c - vertex_b).length();
        let side3 = (vertex_b - vertex_a).length();

        let s = (side1 + side2 + side3) / 2.0;

        (s * (s - side1) * (s - side2) * (s - side3)).sqrt()
    }

    pub fn area_fast(&self) -> f64 {
        // Faster approximate area calculation
        let edge1 = self.c() - self.a();
        let edge2 = self.b() - self.a();
        0.5 * edge1.cross(edge2).length()
    }

    pub fn midpoint(&self) -> Vector {
        // Precompute vertices to avoid redundant calls
        let vertex_a = self.a();
        let vertex_b = self.b();
        let vertex_c = self.c();

        (vertex_a + vertex_b + vertex_c) / 3.0
    }
}

