use corrosive_ecs_renderer_backend::bytemuck;
use corrosive_position::glam::Vec2;
use corrosive_position::comp::Position;

#[derive(bytemuck::Pod, bytemuck::Zeroable, Debug, Clone, Copy)]
#[bytemuck(crate = "self::bytemuck")]
#[repr(C)]
pub struct Vertex2D {
    pub position: [f32; 3],
    pub uv: [f32; 2],
}


#[derive(Debug, Clone, Copy, PartialEq,Default)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

impl Point2D {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn from_position(position: &Position) -> Self {
        let loc = position.global_position();
        Self { x: loc.x, y: loc.y }
    }

    pub fn to_vec(&self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }
}

#[derive(Debug, Clone)]
pub struct Triangle2D {
    pub vertices: [Point2D; 3],
    pub neighbors: [Option<usize>; 3],
    pub center: Point2D,
}

impl Triangle2D {
    pub fn new(v0: Point2D, v1: Point2D, v2: Point2D) -> Self {
        let center = Point2D::new((v0.x + v1.x + v2.x) / 3.0, (v0.y + v1.y + v2.y) / 3.0);

        Self {
            vertices: [v0, v1, v2],
            neighbors: [None, None, None],
            center,
        }
    }

    pub fn contains_point(&self, point: Point2D) -> bool {
        let v0 = self.vertices[0];
        let v1 = self.vertices[1];
        let v2 = self.vertices[2];

        let d1 = sign(point, v0, v1);
        let d2 = sign(point, v1, v2);
        let d3 = sign(point, v2, v0);

        let has_neg = (d1 < 0.0) || (d2 < 0.0) || (d3 < 0.0);
        let has_pos = (d1 > 0.0) || (d2 > 0.0) || (d3 > 0.0);

        !(has_neg && has_pos)
    }

    pub fn get_edge(&self, edge_idx: usize) -> (Point2D, Point2D) {
        match edge_idx {
            0 => (self.vertices[0], self.vertices[1]),
            1 => (self.vertices[1], self.vertices[2]),
            2 => (self.vertices[2], self.vertices[0]),
            _ => panic!("Invalid edge index"),
        }
    }
}

fn sign(p1: Point2D, p2: Point2D, p3: Point2D) -> f32 {
    (p1.x - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (p1.y - p3.y)
}