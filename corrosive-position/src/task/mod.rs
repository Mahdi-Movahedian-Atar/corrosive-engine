use corrosive_ecs_core::ecs_core::{Arch, Member};
use corrosive_ecs_core_macro::task;
use crate::comp::Position;

#[task]
pub fn update_corrosive_position(pos: Arch<(&Member<Position>,)>){
    pos.iter().for_each(|p| {p.0.dry_f_write().unwrap_mut().dirty = false;})
}