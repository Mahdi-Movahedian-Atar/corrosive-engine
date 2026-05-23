use crate::comp::{Position, UpdatePosition};
use corrosive_ecs_core::ecs_core::{Arch, Locked, LockedRef, Member, Ref, Reference};
use corrosive_ecs_core_macro::task;
use std::panic::Location;

#[task]
pub fn update_position(
    positions: Arch<(&Member<Position>,)>,
    updatable: Arch<(&Member<Position>, &dyn UpdatePosition)>,
) {
    for (i, j) in updatable.iter() {
        if let Reference::Some(t) = &*i.f_read() {
            if t.dirty {
                j.update(t)
            }
        }
    }
    for (i, j) in positions.iter().enumerate() {
        let mut lock = j.0.dry_f_write();
        if let Reference::Some(t) = &mut *lock {
            if t.dirty {
                t.dirty = false;
            }
        } else {
            positions.remove(i)
        }
    }
}
