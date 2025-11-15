use corrosive_ecs_core_macro::corrosive_engine_builder;
pub mod comp;
pub mod task;
pub mod position_operations;

fn main() {
    println!("Hello, world!");
}

corrosive_engine_builder!(
    update "update_corrosive_position",
    group "position" before_task "update_corrosive_position"
);
