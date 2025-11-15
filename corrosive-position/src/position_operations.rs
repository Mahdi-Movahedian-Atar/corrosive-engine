use crate::comp::Position;
use corrosive_ecs_core::ecs_core::{Member, Reference};
use glam::{Mat4, Quat, Vec2, Vec3, Vec4, quat};
use std::ops::Add;
use std::sync::{RwLockReadGuard, RwLockWriteGuard};

pub struct Move<'a> {
    member: &'a Member<Position>,
    step: Step,
    lock: Lock<'a>,
}
pub struct ExpiredValue {}
enum Lock<'a> {
    Lock(RwLockWriteGuard<'a, Reference<Position>>),
    NotLock,
}
impl Lock<'_> {
    fn drop(mut self) {
        self = Lock::NotLock
    }
    fn unwrap(&mut self) -> &mut Position {
        match self {
            Lock::Lock(v) => v.unwrap_mut(),
            Lock::NotLock => {
                panic!("Lock does not exists")
            }
        }
    }
}
#[derive(PartialEq, Debug)]
enum Step {
    Local,
    Global((Vec3, Quat, Vec3)),
    Error,
}
impl<'a> Move<'a> {
    pub fn start(member: &'a Member<Position>) -> Self {
        let mut lock = member.dry_f_write();
        if !lock.is_expired() {
            Self {
                member,
                step: Step::Local,
                lock: Lock::Lock(lock),
            }
        } else {
            Self {
                member,
                step: Step::Error,
                lock: Lock::NotLock,
            }
        }
    }
    pub fn finish(mut self) -> Result<(), ExpiredValue> {
        match &self.step {
            Step::Local => self.to_global(),
            Step::Global(..) => self.to_local(),
            _ => {}
        }
        self.lock.unwrap().dirty = true;
        self.lock.drop();
        self.member.shared_behavior();
        if self.step == Step::Error {
            Ok(())
        } else {
            Err(ExpiredValue {})
        }
    }

    pub fn set_rotation_local(mut self, angles: Quat) -> Self {
        match self.step {
            Step::Local => {
                self.lock.unwrap().rotation = angles;
                self
            }
            Step::Global(..) => {
                self.to_local();
                self.set_rotation_local(angles)
            }
            Step::Error => self,
        }
    }
    pub fn set_rotation_global(mut self, angles: Quat) -> Self {
        match self.step {
            Step::Global((s, mut r, p)) => {
                r = angles;
                self.step = Step::Global((s, r, p));
                self
            }
            Step::Local => {
                self.to_global();
                self.set_rotation_global(angles)
            }
            Step::Error => self,
        }
    }
    pub fn rotate_around_local(mut self, angle: f32, axis: Vec3) -> Self {
        match self.step {
            Step::Local => {
                let mut r = self.lock.unwrap().rotation;
                self.lock.unwrap().rotation = r * Quat::from_axis_angle(axis, angle);
                self
            }
            Step::Global(..) => {
                self.to_local();
                self.rotate_around_local(angle, axis)
            }
            Step::Error => self,
        }
    }
    pub fn rotate_around_global(mut self, angle: f32, axis: Vec3) -> Self {
        match self.step {
            Step::Global((s, mut r, p)) => {
                r = r * Quat::from_axis_angle(axis, angle);
                self.step = Step::Global((s, r, p));
                self
            }
            Step::Local => {
                self.to_global();
                self.rotate_around_global(angle, axis)
            }
            Step::Error => self,
        }
    }
    pub fn look_at(mut self, target: Vec3) -> Self {
        match self.step {
            Step::Global((_, mut r, p)) => {
                let forward = (target - p).normalize();

                r = Mat4::from_cols(Vec4::X, Vec4::Y, forward.extend(0.0), Vec4::W)
                    .to_scale_rotation_translation()
                    .1;

                self
            }
            Step::Local => {
                self.to_global();
                self.look_at(target)
            }
            Step::Error => self,
        }
    }
    pub fn look_at_member(mut self, target: &Member<Position>) -> Self {
        let target = match &*target.f_read() {
            Reference::Some(v) => v.global.to_scale_rotation_translation().2,
            Reference::Expired => return self,
        };
        self.look_at(target)
    }

    pub fn set_transition_local(mut self, position: Vec3) -> Self {
        match self.step {
            Step::Local => {
                self.lock.unwrap().position = position;
                self
            }
            Step::Global(..) => {
                self.to_local();
                self.set_transition_local(position)
            }
            Step::Error => self,
        }
    }
    pub fn set_transition_global(mut self, position: Vec3) -> Self {
        match self.step {
            Step::Global((s, r, mut p)) => {
                p = position;
                self.step = Step::Global((s, r, p));
                self
            }
            Step::Local => {
                self.to_global();
                self.set_transition_global(position)
            }
            Step::Error => self,
        }
    }
    pub fn transition_local(mut self, position: Vec3) -> Self {
        match self.step {
            Step::Local => {
                self.lock.unwrap().position += position;
                self
            }
            Step::Global(..) => {
                self.to_local();
                self.transition_local(position)
            }
            Step::Error => self,
        }
    }
    pub fn transition_global(mut self, position: Vec3) -> Self {
        match self.step {
            Step::Global((s, r, mut p)) => {
                p += position;
                self.step = Step::Global((s, r, p));
                self
            }
            Step::Local => {
                self.to_global();
                self.transition_global(position)
            }
            Step::Error => self,
        }
    }

    pub fn set_scale_local(mut self, scale: Vec3) -> Self {
        match self.step {
            Step::Local => {
                self.lock.unwrap().scale = scale;
                self
            }
            Step::Global(..) => {
                self.to_local();
                self.set_scale_local(scale)
            }
            Step::Error => self,
        }
    }
    pub fn set_scale_global(mut self, scale: Vec3) -> Self {
        match self.step {
            Step::Global((mut s, r, p)) => {
                s = scale;
                self.step = Step::Global((s, r, p));
                self
            }
            Step::Local => {
                self.to_global();
                self.set_scale_global(scale)
            }
            Step::Error => self,
        }
    }
    pub fn scale_local(mut self, scale: Vec3) -> Self {
        match self.step {
            Step::Local => {
                self.lock.unwrap().scale += scale;
                self
            }
            Step::Global(..) => {
                self.to_local();
                self.scale_local(scale)
            }
            Step::Error => self,
        }
    }
    pub fn scale_global(mut self, scale: Vec3) -> Self {
        match self.step {
            Step::Global((mut s, r, p)) => {
                s += scale;
                self.step = Step::Global((s, r, p));
                self
            }
            Step::Local => {
                self.to_global();
                self.scale_global(scale)
            }
            Step::Error => self,
        }
    }

    fn to_global(&mut self) {
        match &self.step {
            Step::Global(_) => {}
            Step::Error => {}
            Step::Local => {
                let s = self.lock.unwrap();
                let parents_transform = match self.member.get_parent() {
                    None => {
                        s.global =
                            Mat4::from_scale_rotation_translation(s.scale, s.rotation, s.position);
                        self.step = Step::Global((s.scale, s.rotation, s.position));
                        return;
                    }
                    Some(v) => match &*v.f_read() {
                        Reference::Some(v) => v.global,
                        Reference::Expired => {
                            self.step = Step::Global(s.global.to_scale_rotation_translation());
                            return;
                        }
                    },
                };
                s.global = parents_transform
                    * Mat4::from_scale_rotation_translation(s.scale, s.rotation, s.position);
                self.step = Step::Global(
                    (parents_transform
                        * Mat4::from_scale_rotation_translation(s.scale, s.rotation, s.position))
                    .to_scale_rotation_translation(),
                );
                return;
            }
        }
    }
    fn to_local(&mut self) {
        match &self.step {
            Step::Local => {}
            Step::Error => {}
            Step::Global((scale, rotation, position)) => {
                let s = self.lock.unwrap();
                let inv_parents_transform = match self.member.get_parent() {
                    None => {
                        s.scale = scale.clone();
                        s.rotation = rotation.clone();
                        s.position = position.clone();
                        s.global =
                            Mat4::from_scale_rotation_translation(*scale, *rotation, *position);
                        self.step = Step::Local;
                        return;
                    }
                    Some(v) => match &*v.f_read() {
                        Reference::Some(v) => v.global.inverse(),
                        Reference::Expired => {
                            s.scale = scale.clone();
                            s.rotation = rotation.clone();
                            s.position = position.clone();
                            s.global =
                                Mat4::from_scale_rotation_translation(*scale, *rotation, *position);
                            self.step = Step::Local;
                            return;
                        }
                    },
                };
                let (scale, rotation, translation) =
                    (inv_parents_transform * s.global).to_scale_rotation_translation();
                s.scale = scale;
                s.rotation = rotation;
                s.position = translation;
                self.step = Step::Local;
                return;
            }
        }
    }
}
