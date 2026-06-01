use corrosive_ecs_core_macro::corrosive_engine_builder;

pub mod comp;
pub mod position_operations;
pub mod task;

pub use glam;

corrosive_engine_builder! {
    update "update_position",
}
