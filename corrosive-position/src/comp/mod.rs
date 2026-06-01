use corrosive_ecs_core::ecs_core::SharedBehavior;
use corrosive_ecs_core_macro::{Component, trait_bound};
use glam::{Mat4, Quat, Vec3};

#[derive(Debug, Clone, PartialEq, Component)]
pub struct Position {
    pub(crate) position: Vec3,
    pub(crate) rotation: Quat,
    pub(crate) scale: Vec3,
    pub(crate) global: Mat4,
    pub(crate) dirty: bool,
}
impl Default for Position {
    fn default() -> Self {
        Position::NEW
    }
}

impl Position {
    pub const NEW: Self = Position {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
        global: Mat4::IDENTITY,
        dirty: true,
    };
    pub fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Position {
            position,
            rotation,
            scale,
            global: Mat4::from_scale_rotation_translation(scale, rotation, position),
            dirty: true,
        }
    }
    pub fn uniform(&self) -> [f32; 16] {
        self.global.to_cols_array()
    }
    pub fn view(&self) -> Mat4 {
        self.global.inverse()
    }

    pub fn local_position(&self) -> &Vec3 {
        &self.position
    }
    pub fn local_rotation(&self) -> &Quat {
        &self.rotation
    }
    pub fn local_scale(&self) -> &Vec3 {
        &self.scale
    }
    pub fn global_position(&self) -> Vec3 {
        self.global.to_scale_rotation_translation().2
    }
    pub fn global_rotation(&self) -> Quat {
        self.global.to_scale_rotation_translation().1
    }
    pub fn global_scale(&self) -> Vec3 {
        self.global.to_scale_rotation_translation().0
    }
    pub fn is_dirty(&self) -> &bool {
        &self.dirty
    }
}
impl SharedBehavior for Position {
    fn shaded_add_behavior(&mut self, parent: &Self) {
        self.global = parent.global
            * Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position);
        self.dirty = true;
    }

    fn shaded_remove_behavior(&mut self) {
        self.global =
            Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position);
        self.dirty = true;
    }
}

#[trait_bound]
pub trait UpdatePosition {
    fn update(&self, position: &Position);
}
