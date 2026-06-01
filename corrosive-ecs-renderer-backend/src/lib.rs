use crate::comp::State;
use corrosive_ecs_core_macro::corrosive_engine_builder;

pub mod assets;
pub mod color;
#[allow(static_mut_refs)]
pub mod comp;
#[allow(static_mut_refs)]
pub mod material;
#[allow(static_mut_refs)]
pub mod public_functions;
#[allow(static_mut_refs)]
pub mod render_graph;
#[allow(static_mut_refs)]
mod slang;
#[allow(static_mut_refs)]
pub mod task;

pub use image;
pub use wgpu;
pub use winit;
pub use bytemuck;

pub(crate) static mut STATE: Option<State> = None;

corrosive_engine_builder!(
    setup "run_renderer"
);
