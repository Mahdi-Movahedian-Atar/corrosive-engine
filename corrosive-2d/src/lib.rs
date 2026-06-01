pub mod comp;
pub mod material2d;
pub mod mesh2d;
mod render;
pub mod task;

use corrosive_ecs_core_macro::corrosive_engine_builder;

fn main() {
    println!("Hello, world!");
}

corrosive_engine_builder!(
    setup "start_2d_renderer" after "run_renderer",
    update "update_2d_positions" before "update_position",
);
