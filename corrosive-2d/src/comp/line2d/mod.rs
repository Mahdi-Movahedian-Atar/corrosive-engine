use corrosive_position::glam::Mat4;
use corrosive_asset_manager::asset_server::{Asset, AssetObject, AssetServer};
use corrosive_asset_manager::dynamic_hasher;
use corrosive_asset_manager_macro::static_hasher;
use corrosive_ecs_core::trait_for;
use corrosive_ecs_core_macro::Component;
use corrosive_ecs_renderer_backend::assets::{BindGroupLayoutAsset, PipelineAsset, TextureAsset};
use corrosive_ecs_renderer_backend::bytemuck;
use corrosive_ecs_renderer_backend::color::Color;
use corrosive_ecs_renderer_backend::public_functions::{create_bind_group, create_bind_group_layout, create_buffer_init, create_pipeline, create_pipeline_layout, create_sampler, create_shader_module, get_resolution_bind_group, get_resolution_bind_group_layout, get_surface_format, write_to_buffer};
use corrosive_ecs_renderer_backend::wgpu::{BindGroup, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, BlendState, Buffer, BufferAddress, BufferBindingType, BufferUsages, ColorTargetState, ColorWrites, Face, FragmentState, FrontFace, PipelineLayoutDescriptor, PolygonMode, PrimitiveState, PrimitiveTopology, RenderPass, RenderPipelineDescriptor, SamplerBindingType, SamplerDescriptor, ShaderStages, TextureSampleType, TextureViewDescriptor, TextureViewDimension, VertexAttribute, VertexBufferLayout, VertexFormat, VertexState, VertexStepMode};
use corrosive_position::comp::{Position, UpdatePosition};
use crate::comp::sprite2d::{Sprite2D, Sprite2DObject};
use crate::material2d::{Material2D, Material2DWrapper};
use crate::mesh2d::{Point2D, Vertex2D};
use crate::render::{RenderObject, PROJECTION_MATRIX_BUFFER, RENDERABLE_OBJECTS, VIEW_MATRIX_BUFFER};

pub struct Line2d{
    pub start:Point2D,
    pub end:Point2D,
    pub color: Color,
    pub thickness: f32
}
impl Line2d {
    fn to_line_data(&self) -> Line2DData{
        Line2DData{
            start: [self.start.x,self.start.y],
            end: [self.end.x,self.end.y],
            color: self.color.to_array(),
            thickness: self.thickness,
        }
    }
}

impl Default for Line2d {
    fn default() -> Self {
        Self{
            start:Point2D::default(),
            end:Point2D::default(),
            color: Color::GRAY(1.0),
            thickness: 0.1
    }
    }
}
#[repr(C)]
#[derive(Copy, Clone,bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "self::bytemuck")]
struct Line2DData{
    start:[f32;2],
    end:[f32;2],
    color:[f32;4],
    thickness:f32,
}

pub(crate) struct LineCanvas2DObject {
    pipeline_asset: Asset<PipelineAsset>,
    bind_group: BindGroup,
    instance_buffer: Buffer,
    mat_bind_group: &'static BindGroup,
    instance_count:u32,
    depth: f32,
}
impl RenderObject for LineCanvas2DObject {
    fn depth(&self) -> f32 {
        self.depth
    }

    fn set_depth(&mut self, depth: f32) {
        self.depth = depth
    }

    fn draw(&self, render_pass: &mut RenderPass) {
        render_pass.set_pipeline(&self.pipeline_asset.get().layout);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.set_bind_group(1, get_resolution_bind_group(), &[]);
        render_pass.set_bind_group(2, self.mat_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.instance_buffer.slice(..));
        render_pass.draw(0..4, 0..self.instance_count);
    }

    fn name(&self) -> &str {
        "LineCanvas2D"
    }
}

#[derive(Component)]
pub struct LineCanvas2D {
    id: u64,

    bind_group_layout_asset: Asset<BindGroupLayoutAsset>,
    transformation_buffer: Buffer,
    material: Box<dyn Material2DWrapper + Send + Sync>,
}

trait_for!(trait UpdatePosition => LineCanvas2D);

pub struct LineCanvas2DDescriptor< T: Material2D + 'static + Send + Sync + AssetObject> {
    pub material: Asset<T>,
}
impl<T: Material2D + 'static + Send + Sync + AssetObject> Default for LineCanvas2DDescriptor< T> {
    fn default() -> Self {
        Self {
            material: AssetServer::get_or_add(static_hasher!("LineDefault"), || Ok(T::default())),
        }
    }
}
impl LineCanvas2D {
    pub fn new(
        lines: &[Line2d],
        descriptor: &LineCanvas2DDescriptor<impl Material2D + Send + Sync + AssetObject>,
    ) -> Self {
        let bind_group_layout_asset = AssetServer::add_sync(static_hasher!("LineCanvas2D"), || {
            Ok(BindGroupLayoutAsset {
                layout: create_bind_group_layout(&BindGroupLayoutDescriptor {
                    entries: &[
                        BindGroupLayoutEntry {
                            binding: 0,
                            visibility: ShaderStages::VERTEX_FRAGMENT,
                            ty: BindingType::Buffer {
                                ty: BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        BindGroupLayoutEntry {
                            binding: 1,
                            visibility: ShaderStages::VERTEX_FRAGMENT,
                            ty: BindingType::Buffer {
                                ty: BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        BindGroupLayoutEntry {
                            binding: 2,
                            visibility: ShaderStages::VERTEX_FRAGMENT,
                            ty: BindingType::Buffer {
                                ty: BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                    ],
                    label: Some("line_canvas_2d_bind_group_layout"),
                }),
            })
        });

        //pipeline
        let pipeline_asset: Asset<PipelineAsset> = AssetServer::add_sync(
            dynamic_hasher(format!("line_canvas_2d_{}", descriptor.material.get().get_name()).as_str()),
            || {
                let material2d = descriptor.material.get();
                let shader = material2d.get_shader();
                Ok(PipelineAsset {
                    layout: create_pipeline(&RenderPipelineDescriptor {
                        label: format!("line_canvas_2d_{}", material2d.get_name()).as_str().into(),
                        layout: Some(&create_pipeline_layout(&PipelineLayoutDescriptor {
                            label: "line_canvas_2d_pipeline_layout".into(),
                            bind_group_layouts: &[
                                Some(&bind_group_layout_asset.get().layout),
                                Some(get_resolution_bind_group_layout()),
                                     Some(&material2d.get_bind_group_layout().get().layout),
                            ],
                            immediate_size: 0,
                        })),
                        vertex: VertexState {
                            module: &create_shader_module(shader.0, shader.1.as_str()),
                            entry_point: "vs_main".into(),
                            compilation_options: Default::default(),
                            buffers: &[VertexBufferLayout{
                                array_stride: size_of::<Line2DData>() as BufferAddress,
                                step_mode: VertexStepMode::Instance,
                                attributes: &[
                                    VertexAttribute {
                                        offset: 0,
                                        shader_location: 0,
                                        format: VertexFormat::Float32x2,
                                    },
                                    VertexAttribute {
                                        offset: size_of::<[f32; 2]>() as BufferAddress,
                                        shader_location: 1,
                                        format: VertexFormat::Float32x2,
                                    },
                                    VertexAttribute {
                                        offset: size_of::<[f32; 4]>() as BufferAddress,
                                        shader_location: 2,
                                        format: VertexFormat::Float32x4,
                                    },
                                    VertexAttribute {
                                        offset: size_of::<[f32; 8]>() as BufferAddress,
                                        shader_location: 3,
                                        format: VertexFormat::Float32,
                                    },
                                ],
                            }],
                        },
                        primitive: PrimitiveState {
                            topology: PrimitiveTopology::TriangleStrip,
                            strip_index_format: None,
                            front_face: FrontFace::Ccw,
                            cull_mode: Face::Front.into(),
                            unclipped_depth: false,
                            polygon_mode: PolygonMode::Fill,
                            conservative: false,
                        },
                        depth_stencil: None,
                        multisample: Default::default(),
                        fragment: FragmentState {
                            module: &create_shader_module(shader.0, shader.1.as_str()),
                            entry_point: "fs_main".into(),
                            compilation_options: Default::default(),
                            targets: &[ColorTargetState {
                                format: get_surface_format(),
                                blend: Some(BlendState::ALPHA_BLENDING),
                                write_mask: ColorWrites::ALL,
                            }
                                .into()],
                        }
                            .into(),
                        cache: None,
                        multiview_mask: None,
                    }),
                })
            },
        );

        let transformation_buffer = create_buffer_init(
            "line_canvas_2d_transformation_matrix",
            bytemuck::cast_slice(&Mat4::ZERO.to_cols_array()),
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );

        let line_buffer = create_buffer_init("line_canvas_2d_lines_buffer",
                                             bytemuck::cast_slice(&lines.into_iter().map(|x|{x.to_line_data()}).collect::<Vec<_>>()),
                                             BufferUsages::VERTEX | BufferUsages::COPY_DST,);

        LineCanvas2D {
            id: RENDERABLE_OBJECTS.write().unwrap().insert(Box::new(LineCanvas2DObject{
                pipeline_asset,
                mat_bind_group: descriptor.material.get().get_bind_group(),
                bind_group: create_bind_group(
                    "line_canvas_2d_bind_group",
                    &bind_group_layout_asset.get().layout,
                    &[
                        BindGroupEntry {
                            binding: 0,
                            resource: BindingResource::Buffer(transformation_buffer.as_entire_buffer_binding()),
                        },
                        BindGroupEntry {
                            binding: 1,
                            resource: BindingResource::Buffer(match &*VIEW_MATRIX_BUFFER.read().unwrap() {
                                None => {panic!("2d entities must be created after start_2d_renderer")}
                                Some(t) => {t.as_entire_buffer_binding()}
                            }),
                        },
                        BindGroupEntry {
                            binding: 2,
                            resource: BindingResource::Buffer(match &*PROJECTION_MATRIX_BUFFER.read().unwrap() {
                                None => {panic!("2d entities must be created after start_2d_renderer")}
                                Some(t) => {t.as_entire_buffer_binding()}
                            }),
                        },
                    ],
                ),
                depth: 0.0,
                instance_buffer: line_buffer,
                instance_count: lines.len() as u32,
            })),
            bind_group_layout_asset: bind_group_layout_asset.clone(),
            transformation_buffer,
            material: descriptor.material.get().generate_wrapper(descriptor.material.clone()),

        }
    }
}
impl UpdatePosition for LineCanvas2D {
    fn update(&self, position: &Position) {
        write_to_buffer(
            &self.transformation_buffer,
            0,
            bytemuck::cast_slice(&position.uniform()),
        );
        let mut lock = RENDERABLE_OBJECTS.write().unwrap();
        match lock.get_mut(self.id) {
            None => {}
            Some(t) => {
                t.set_depth(position.global_position().z);
                lock.update_depth(self.id);
            }
        }
    }
}
impl Drop for LineCanvas2D {
    fn drop(&mut self) {
        RENDERABLE_OBJECTS.write().unwrap().remove(self.id);
    }
}