use crate::material2d::{Material2D, Material2DWrapper};
use crate::mesh2d::Vertex2D;
use crate::render::{
    RenderObject, PROJECTION_MATRIX_BUFFER, RENDERABLE_OBJECTS, VIEW_MATRIX_BUFFER,
};
use corrosive_asset_manager::asset_server::{Asset, AssetObject, AssetServer};
use corrosive_asset_manager::dynamic_hasher;
use corrosive_asset_manager_macro::static_hasher;
use corrosive_ecs_core::trait_for;
use corrosive_ecs_core_macro::Component;
use corrosive_ecs_renderer_backend::assets::{BindGroupLayoutAsset, PipelineAsset, TextureAsset};
use corrosive_ecs_renderer_backend::color::Color;
use corrosive_ecs_renderer_backend::public_functions::{
    create_bind_group, create_bind_group_layout, create_buffer_init, create_pipeline,
    create_pipeline_layout, create_sampler, create_shader_module, get_resolution_bind_group,
    get_resolution_bind_group_layout, get_surface_format, write_to_buffer,
};
use corrosive_ecs_renderer_backend::{bytemuck, wgpu};
use corrosive_ecs_renderer_backend::wgpu::hal::DynCommandEncoder;
use corrosive_ecs_renderer_backend::wgpu::{
    AddressMode, BindGroup, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry,
    BindingResource, BindingType, BlendComponent, BlendFactor, BlendOperation, BlendState, Buffer,
    BufferAddress, BufferBindingType, BufferUsages, ColorTargetState, ColorWrites, Face,
    FilterMode, FragmentState, FrontFace, PipelineLayoutDescriptor, PolygonMode, PrimitiveState,
    PrimitiveTopology, RenderPass, RenderPipelineDescriptor, SamplerBindingType, SamplerDescriptor,
    ShaderStages, TextureSampleType, TextureViewDescriptor, TextureViewDimension, VertexAttribute,
    VertexBufferLayout, VertexFormat, VertexState, VertexStepMode,
};
use corrosive_position::comp::{Position, UpdatePosition};
use corrosive_position::glam::Mat4;
use std::ops::Deref;
use std::sync::RwLockReadGuard;

pub(crate) struct Sprite2DObject {
    pipeline_asset: Asset<PipelineAsset>,
    bind_group: BindGroup,
    vertex_buffer: Buffer,
    mat_bind_group: &'static BindGroup,
    depth: f32,
}
impl RenderObject for Sprite2DObject {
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
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.draw(0..4, 0..1)
    }

    fn name(&self) -> &str {
        "Sprite2D"
    }
}

#[derive(Component)]
pub struct Sprite2D {
    id: u64,

    texture: Asset<TextureAsset>,
    bind_group_layout_asset: Asset<BindGroupLayoutAsset>,
    transformation_buffer: Buffer,
    material: Box<dyn Material2DWrapper + Send + Sync>,
}
trait_for!(trait UpdatePosition => Sprite2D);
pub struct Sprite2DDescriptor<'a, T: Material2D + 'static + Send + Sync + AssetObject> {
    pub sampler_describer: SamplerDescriptor<'a>,
    pub material: Asset<T>,
}
impl<T: Material2D + 'static + Send + Sync + AssetObject> Default for Sprite2DDescriptor<'_, T> {
    fn default() -> Self {
        Self {
            sampler_describer: SamplerDescriptor::default(),
            material: AssetServer::get_or_add(static_hasher!("SpriteDefault"), || Ok(T::default())),
        }
    }
}
impl Sprite2D {
    pub fn new(
        texture: &Asset<TextureAsset>,
        descriptor: &Sprite2DDescriptor<impl Material2D + Send + Sync + AssetObject>,
    ) -> Self {
        //texture_data
        let diffuse_texture_view = texture
            .get()
            .texture
            .create_view(&TextureViewDescriptor::default());
        let diffuse_sampler = create_sampler(&descriptor.sampler_describer);

        let bind_group_layout_asset = AssetServer::add_sync(static_hasher!("Rect2D"), || {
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
                        BindGroupLayoutEntry {
                            binding: 3,
                            visibility: ShaderStages::FRAGMENT,
                            ty: BindingType::Texture {
                                multisampled: false,
                                view_dimension: TextureViewDimension::D2,
                                sample_type: TextureSampleType::Float { filterable: true },
                            },
                            count: None,
                        },
                        BindGroupLayoutEntry {
                            binding: 4,
                            visibility: ShaderStages::FRAGMENT,
                            ty: BindingType::Sampler(SamplerBindingType::Filtering),
                            count: None,
                        },
                    ],
                    label: Some("rect_2d_bind_group_layout"),
                }),
            })
        });

        //pipeline
        let pipeline_asset: Asset<PipelineAsset> = AssetServer::add_sync(
            dynamic_hasher(format!("Rect2d_{}", descriptor.material.get().get_name()).as_str()),
            || {
                let material2d = descriptor.material.get();
                let shader = material2d.get_shader();
                Ok(PipelineAsset {
                    layout: create_pipeline(&RenderPipelineDescriptor {
                        label: format!("Rect2d_{}", material2d.get_name()).as_str().into(),
                        layout: Some(&create_pipeline_layout(&PipelineLayoutDescriptor {
                            label: "rect_2d_pipeline_layout".into(),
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
                            buffers: &[VertexBufferLayout {
                                array_stride: size_of::<Vertex2D>() as BufferAddress,
                                step_mode: VertexStepMode::Vertex,
                                attributes: &[
                                    VertexAttribute {
                                        format: VertexFormat::Float32x3,
                                        offset: 0,
                                        shader_location: 0,
                                    },
                                    VertexAttribute {
                                        format: VertexFormat::Float32x2,
                                        offset: size_of::<[f32; 3]>() as BufferAddress,
                                        shader_location: 1,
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
            "Sprite2d_transformation_matrix",
            bytemuck::cast_slice(&Mat4::ZERO.to_cols_array()),
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );

        Sprite2D {
            id: RENDERABLE_OBJECTS.write().unwrap().insert(Box::new(Sprite2DObject{
                pipeline_asset,
                mat_bind_group: descriptor.material.get().get_bind_group(),
                bind_group: create_bind_group(
                    "rect_2d_bind_group",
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
                        BindGroupEntry {
                            binding: 3,
                            resource: BindingResource::TextureView(&diffuse_texture_view),
                        },
                        BindGroupEntry {
                            binding: 4,
                            resource: BindingResource::Sampler(&diffuse_sampler),
                        },
                    ],
                ),
                vertex_buffer: create_buffer_init(
                    "rect_2d_vertex_buffer",
                    bytemuck::cast_slice(&[
                        Vertex2D {
                            position: [-0.5f32, 0.5f32, 0f32],
                            uv: [0f32, 0f32],
                        },
                        Vertex2D {
                            position: [0.5f32, 0.5f32, 0f32],
                            uv: [1f32, 0f32],
                        },
                        Vertex2D {
                            position: [-0.5f32, -0.5f32, 0f32],
                            uv: [0f32, 1f32],
                        },
                        Vertex2D {
                            position: [0.5f32, -0.5f32, 0f32],
                            uv: [1f32, 1f32],
                        },
                    ]),
                    BufferUsages::VERTEX,
                ),
                depth: 0.0,
            })),
            texture: texture.clone(),
            bind_group_layout_asset: bind_group_layout_asset.clone(),
            transformation_buffer,
            material: descriptor.material.get().generate_wrapper(descriptor.material.clone()),

        }
    }
}
impl UpdatePosition for Sprite2D {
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
impl Drop for Sprite2D {
    fn drop(&mut self) {
        RENDERABLE_OBJECTS.write().unwrap().remove(self.id);
    }
}
/*impl Mesh2D for Sprite2D {
    fn draw(&self, render_pass: &mut RenderPass) {
        render_pass.set_bind_group(2, &self.bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.draw(0..4, 0..1)
    }

    fn update(&self, render_pass: &mut RenderPass) {
        render_pass.set_bind_group(0, &self.bind_group, &[]);
    }

    fn name<'a>(&self) -> &'a str {
        "Rect2D"
    }

    fn get_bind_group_layout_desc(&self) -> &Asset<BindGroupLayoutAsset> {
        &self.bind_group_layout_asset
    }
}*/
