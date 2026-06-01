use corrosive_asset_manager::asset_server::{Asset, AssetServer};
use corrosive_asset_manager_macro::{static_hasher, Asset};
use corrosive_ecs_core::ecs_core::Res;
use corrosive_ecs_renderer_backend::assets::BindGroupLayoutAsset;
use corrosive_ecs_renderer_backend::color::Color;
use corrosive_ecs_renderer_backend::material::{Material, MaterialDesc};
use corrosive_ecs_renderer_backend::public_functions::*;
use corrosive_ecs_renderer_backend::wgpu::*;

pub trait Material2DWrapper {
    fn get_bind_group(&self) -> &'static BindGroup;
}
pub trait Material2D: Material + Send + Sync {
    fn generate_wrapper(&self, asset: Asset<Self>) -> Box<dyn Material2DWrapper + Send + Sync>
    where
        Self: Sized;

    fn default() -> Self;
}

#[derive(Clone, Asset)]
pub struct Sprite2DMaterial {
    pub overlay_color: Color,
    overlay_color_buffer: Buffer,
    bind_group: BindGroup,
}
impl Sprite2DMaterial {
    pub fn new(overlay_color: Color) -> Self {
        let buffer = create_buffer_init(
            "Image2DMaterialOverlayColorBuffer",
            &overlay_color.to_bytes(),
            BufferUsages::UNIFORM,
        );
        Self {
            overlay_color,
            bind_group: create_bind_group(
                "Image2DMaterialBingGroup",
                &Sprite2DMaterial::get_bind_group_layout_desc()
                    .get()
                    .layout,
                &[BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            ),
            overlay_color_buffer: buffer,
        }
    }
    pub fn update(&self) {
        get_queue().write_buffer(
            &self.overlay_color_buffer,
            0,
            &self.overlay_color.to_bytes(),
        );
    }
    pub fn set_color(&mut self, color: Color) {
        self.overlay_color = color;
        get_queue().write_buffer(
            &self.overlay_color_buffer,
            0,
            &self.overlay_color.to_bytes(),
        );
    }
}

impl MaterialDesc for Sprite2DMaterial {
    fn get_name_desc<'a>() -> &'a str {
        "Image2DMaterial"
    }

    fn get_bind_group_layout_desc<'a>() -> Asset<BindGroupLayoutAsset> {
        AssetServer::add(
            static_hasher!("Image2DMaterialBindGroupLayout"),
            move || {
                Ok(BindGroupLayoutAsset {
                    layout: create_bind_group_layout(&BindGroupLayoutDescriptor {
                        label: "Image2DMaterialBindGroupLayoutDescriptor".into(),
                        entries: &[BindGroupLayoutEntry {
                            binding: 0,
                            visibility: ShaderStages::FRAGMENT,
                            ty: BindingType::Buffer {
                                ty: BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        }],
                    }),
                })
            },
        )
    }
}

impl Material for Sprite2DMaterial {
    fn get_bind_group(&self) -> &BindGroup {
        &self.bind_group
    }

    fn get_shader(&self) -> (&str, String) {
        (
            "StandardMaterial2D",
            read_shader("packages/corrosive-2d/shaders/sprite2d.wgsl")
                .expect("failed to read shader"),
        )
    }

    fn get_name(&self) -> &str {
        Sprite2DMaterial::get_name_desc()
    }

    fn get_bind_group_layout(&self) -> Asset<BindGroupLayoutAsset> {
        Sprite2DMaterial::get_bind_group_layout_desc()
    }
}

struct Sprite2DMaterialWrapper {
    asset: Asset<Sprite2DMaterial>,
}
impl Material2DWrapper for Sprite2DMaterialWrapper {
    fn get_bind_group(&self) -> &'static BindGroup {
        self.asset.get().get_bind_group()
    }
}
impl Material2D for Sprite2DMaterial {
    fn generate_wrapper(&self, asset: Asset<Self>) -> Box<dyn Material2DWrapper + Send + Sync> {
        Box::new(Sprite2DMaterialWrapper { asset })
    }

    fn default() -> Self {
        Sprite2DMaterial::new(Color::RGB(1.0, 1.0, 1.0))
    }
}
//Line
#[derive(Clone, Asset)]
pub struct Line2DMaterial {
    pub overlay_color: Color,
    overlay_color_buffer: Buffer,
    bind_group: BindGroup,
}
impl Line2DMaterial {
    pub fn new(overlay_color: Color) -> Self {
        let buffer = create_buffer_init(
            "Image2DMaterialOverlayColorBuffer",
            &overlay_color.to_bytes(),
            BufferUsages::UNIFORM,
        );
        Self {
            overlay_color,
            bind_group: create_bind_group(
                "Line2DMaterialMaterialBingGroup",
                &Sprite2DMaterial::get_bind_group_layout_desc()
                    .get()
                    .layout,
                &[BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            ),
            overlay_color_buffer: buffer,
        }
    }
    pub fn update(&self) {
        get_queue().write_buffer(
            &self.overlay_color_buffer,
            0,
            &self.overlay_color.to_bytes(),
        );
    }
    pub fn set_color(&mut self, color: Color) {
        self.overlay_color = color;
        get_queue().write_buffer(
            &self.overlay_color_buffer,
            0,
            &self.overlay_color.to_bytes(),
        );
    }
}

impl MaterialDesc for Line2DMaterial {
    fn get_name_desc<'a>() -> &'a str {
        "Line2DMaterialMaterial"
    }

    fn get_bind_group_layout_desc<'a>() -> Asset<BindGroupLayoutAsset> {
        AssetServer::add(
            static_hasher!("Line2DMaterialMaterialBindGroupLayout"),
            move || {
                Ok(BindGroupLayoutAsset {
                    layout: create_bind_group_layout(&BindGroupLayoutDescriptor {
                        label: "Line2DMaterialMaterialBindGroupLayoutDescriptor".into(),
                        entries: &[BindGroupLayoutEntry {
                            binding: 0,
                            visibility: ShaderStages::FRAGMENT,
                            ty: BindingType::Buffer {
                                ty: BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        }],
                    }),
                })
            },
        )
    }
}

impl Material for Line2DMaterial {
    fn get_bind_group(&self) -> &BindGroup {
        &self.bind_group
    }

    fn get_shader(&self) -> (&str, String) {
        (
            "Line2DMaterial",
            read_shader("packages/corrosive-2d/shaders/line2d.wgsl")
                .expect("failed to read shader"),
        )
    }

    fn get_name(&self) -> &str {
        Line2DMaterial::get_name_desc()
    }

    fn get_bind_group_layout(&self) -> Asset<BindGroupLayoutAsset> {
        Line2DMaterial::get_bind_group_layout_desc()
    }
}

struct Line2DMaterialWrapper {
    asset: Asset<Line2DMaterial>,
}
impl Material2DWrapper for Line2DMaterialWrapper {
    fn get_bind_group(&self) -> &'static BindGroup {
        self.asset.get().get_bind_group()
    }
}
impl Material2D for Line2DMaterial {
    fn generate_wrapper(&self, asset: Asset<Self>) -> Box<dyn Material2DWrapper + Send + Sync> {
        Box::new(Line2DMaterialWrapper { asset })
    }

    fn default() -> Self {
        Line2DMaterial::new(Color::RGB(1.0, 1.0, 1.0))
    }
}
