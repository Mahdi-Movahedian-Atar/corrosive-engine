use corrosive_ecs_renderer_backend::wgpu::{BindGroup, Buffer, RenderPipeline};

pub struct RenderMeta<'a>{
    pub pipeline: &'a RenderPipeline,
    pub material_bind_group: &'a BindGroup,
    pub transformation_bind_group: &'a BindGroup,
    pub mesh_buffer: &'a Buffer,
    pub index_buffer: &'a Buffer,
    pub index_count: &'a u32
}