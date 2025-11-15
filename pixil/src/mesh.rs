use corrosive_asset_manager::asset_server::{Asset, AssetFile, AssetServer};
use corrosive_asset_manager::dynamic_hasher;
use corrosive_asset_manager_macro::Asset;
use corrosive_ecs_renderer_backend::public_functions::get_device;
use corrosive_ecs_renderer_backend::wgpu;
use corrosive_ecs_renderer_backend::wgpu::util::DeviceExt;
use std::error::Error;
use glam::Vec3;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}
#[derive(Asset)]
pub struct Mesh {
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) index_buffer: wgpu::Buffer,
    pub(crate) index_count: u32,
}
impl AssetFile for Mesh {
    fn load_file(file: &str) -> Result<Self, Box<dyn Error>>
    where
        Self: Sized,
    {
        if file.ends_with(".obj") {
            let (models, _materials) = tobj::load_obj(
                file,
                &tobj::LoadOptions {
                    triangulate: true,
                    single_index: true,
                    ..Default::default()
                },
            )?;

            let mesh = &models[0].mesh;
            let mut vertices = Vec::new();

            for i in 0..(mesh.positions.len() / 3) {
                let pos = [
                    mesh.positions[i * 3],
                    mesh.positions[i * 3 + 1],
                    mesh.positions[i * 3 + 2],
                ];

                let normal = if mesh.normals.is_empty() {
                    [0.0, 0.0, 0.0]
                } else {
                    [
                        mesh.normals[i * 3],
                        mesh.normals[i * 3 + 1],
                        mesh.normals[i * 3 + 2],
                    ]
                };
                let uv = if mesh.texcoords.is_empty() {
                    [0.0, 0.0]
                } else {
                    [
                        mesh.texcoords[i * 2],
                        mesh.texcoords[i * 2 + 1],
                    ]
                };

                vertices.push(Vertex {
                    position: pos,
                    normal,
                    uv
                });
            }

            let device = get_device();

            Ok(Mesh {
                vertex_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Vertex Buffer"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
                index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Index Buffer"),
                    contents: bytemuck::cast_slice(&mesh.indices),
                    usage: wgpu::BufferUsages::INDEX,
                }),
                index_count: mesh.indices.len() as u32,
            })
        } else {
            Err(Box::from("Not a mesh asset"))
        }
    }
}

#[derive(Default, Clone)]
pub struct MeshData {
    vertices: Vec<Vertex>,
    indices:Vec<u32>
}
impl MeshData{
    pub fn new()->Self {
        Self{
            vertices: vec![],
            indices: vec![],
        }}
    pub fn triangle() -> Self {
        let vertices = vec![
            Vertex { position: [0.0, 0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [0.5, 1.0] },
            Vertex { position: [-0.5, -0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0] },
            Vertex { position: [0.5, -0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0] },
        ];
        let indices = vec![0, 1, 2];
        Self { vertices, indices }
    }
    /// A square made from two triangles
    pub fn quad() -> Self {
        let vertices = vec![
            Vertex { position: [-0.5, -0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [0.0, 0.0] },
            Vertex { position: [0.5, -0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [1.0, 0.0] },
            Vertex { position: [0.5, 0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [1.0, 1.0] },
            Vertex { position: [-0.5, 0.5, 0.0], normal: [0.0, 0.0, 1.0], uv: [0.0, 1.0] },
        ];
        let indices = vec![0, 1, 2, 0, 2, 3];
        Self { vertices, indices }
    }
    /// A unit cube centered at origin
    pub fn cube() -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut idx = 0;

        let faces = [
            ([0.0, 0.0, 1.0], [ // +Z
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ]),
            ([0.0, 0.0, -1.0], [ // -Z
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [0.5, 0.5, -0.5],
            ]),
            ([1.0, 0.0, 0.0], [ // +X
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [0.5, 0.5, 0.5],
            ]),
            ([-1.0, 0.0, 0.0], [ // -X
                [-0.5, -0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
                [-0.5, 0.5, -0.5],
            ]),
            ([0.0, 1.0, 0.0], [ // +Y
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ]),
            ([0.0, -1.0, 0.0], [ // -Y
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
            ]),
        ];

        for (normal, corners) in faces {
            let start = idx;
            vertices.extend_from_slice(&[
                Vertex { position: corners[0], normal, uv: [0.0, 0.0] },
                Vertex { position: corners[1], normal, uv: [1.0, 0.0] },
                Vertex { position: corners[2], normal, uv: [1.0, 1.0] },
                Vertex { position: corners[3], normal, uv: [0.0, 1.0] },
            ]);
            indices.extend_from_slice(&[
                start, start + 1, start + 2,
                start, start + 2, start + 3,
            ]);
            idx += 4;
        }

        Self { vertices, indices }
    }
    /// Perform one level of subdivision
    pub fn single_subdivide(&self, smooth: bool) -> Self {
        let mut new_vertices = Vec::new();

        for tri in self.indices.chunks_exact(3) {
            let v0 = to_vec3(self.vertices[tri[0] as usize].position);
            let v1 = to_vec3(self.vertices[tri[1] as usize].position);
            let v2 = to_vec3(self.vertices[tri[2] as usize].position);

            let m0 = (v0 + v1) * 0.5;
            let m1 = (v1 + v2) * 0.5;
            let m2 = (v2 + v0) * 0.5;

            let (v0s, v1s, v2s, m0s, m1s, m2s) = if smooth {
                (
                    v0 * 0.75 + (m0 + m2) * 0.125,
                    v1 * 0.75 + (m0 + m1) * 0.125,
                    v2 * 0.75 + (m1 + m2) * 0.125,
                    m0, m1, m2,
                )
            } else {
                (v0, v1, v2, m0, m1, m2)
            };

            let n = face_normal(v0s, v1s, v2s);

            new_vertices.extend([
                Vertex { position: v0s.to_array(), normal: n.to_array(), uv: [0.0, 0.0] },
                Vertex { position: v1s.to_array(), normal: n.to_array(), uv: [1.0, 0.0] },
                Vertex { position: v2s.to_array(), normal: n.to_array(), uv: [0.5, 1.0] },
                Vertex { position: m0s.to_array(), normal: n.to_array(), uv: [0.5, 0.0] },
                Vertex { position: m1s.to_array(), normal: n.to_array(), uv: [0.75, 0.5] },
                Vertex { position: m2s.to_array(), normal: n.to_array(), uv: [0.25, 0.5] },
            ]);
        }

        // Reindex automatically (not efficient but fine for demo)
        let indices = (0..new_vertices.len() as u32).collect();

        Self { vertices: new_vertices, indices }
    }
    /// Subdivide triangles in the mesh
    ///
    /// * `levels` - number of subdivision iterations
    /// * `smooth` - if true, smooths vertex positions
    pub fn subdivide(&self, levels: usize, smooth: bool) -> Self {
        let mut mesh = self.clone();
        for _ in 0..levels {
            mesh = mesh.single_subdivide(smooth);
        }
        mesh
    }
    pub fn to_mesh(self,name:&str) ->Asset<Mesh> {
        AssetServer::add(dynamic_hasher(name),move||{
            let device = get_device();
            Ok(Mesh {
                vertex_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Vertex Buffer"),
                    contents: bytemuck::cast_slice(&self.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
                index_buffer: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Index Buffer"),
                    contents: bytemuck::cast_slice(&self.indices),
                    usage: wgpu::BufferUsages::INDEX,
                }),
                index_count: self.indices.len() as u32,
            })
        })
    }
}
fn to_vec3(a: [f32; 3]) -> Vec3 {
    Vec3::from_array(a)
}

fn face_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    (b - a).cross(c - a).normalize_or_zero()
}