use crate::corrosive_engine::auto_prelude::*;
use corrosive_ecs_core::ecs_core::EngineArch;
use corrosive_ecs_core::ecs_core::parking_lot::RwLock;
use std::collections::HashSet;
#[derive(Copy, Clone)]
pub struct update_position0<'a> {
    ve0: &'a Vec<(LineCanvas2D, Member<Position>)>,
    rve0: &'a RwLock<HashSet<usize>>,
    ve1: &'a Vec<(LockedRef<Camera2D>, Member<Position>)>,
    rve1: &'a RwLock<HashSet<usize>>,
    len: usize,
}
impl<'a> update_position0<'a> {
    pub fn new(
        ve0: &'a Vec<(LineCanvas2D, Member<Position>)>,
        rve0: &'a RwLock<HashSet<usize>>,
        ve1: &'a Vec<(LockedRef<Camera2D>, Member<Position>)>,
        rve1: &'a RwLock<HashSet<usize>>,
    ) -> Self {
        update_position0 {
            ve0,
            rve0,
            ve1,
            rve1,
            len: ve0.len() + ve1.len(),
        }
    }
}
impl<'a> EngineArch<(&'a Member<Position>,)> for update_position0<'a> {
    fn remove(&self, mut index: usize) {
        if index < self.ve0.len() {
            self.rve0.write().insert(index);
            return;
        };
        index -= self.ve0.len();
        if index < self.ve1.len() {
            self.rve1.write().insert(index);
            return;
        };
        index -= self.ve1.len();
        eprintln!(
            "Warning: index of out of {} is out of bounds",
            "update_position"
        );
    }
    fn len(&self) -> usize {
        self.len
    }
    fn get_item(&self, mut index: usize) -> Option<(&'a Member<Position>,)> {
        if index < self.ve0.len() {
            return Some((&self.ve0[index].1,));
        };
        index -= self.ve0.len();
        if index < self.ve1.len() {
            return Some((&self.ve1[index].1,));
        };
        index -= self.ve1.len();
        None
    }
}
#[derive(Copy, Clone)]
pub struct update_position1<'a> {
    ve0: &'a Vec<(LineCanvas2D, Member<Position>)>,
    rve0: &'a RwLock<HashSet<usize>>,
    len: usize,
}
impl<'a> update_position1<'a> {
    pub fn new(
        ve0: &'a Vec<(LineCanvas2D, Member<Position>)>,
        rve0: &'a RwLock<HashSet<usize>>,
    ) -> Self {
        update_position1 {
            ve0,
            rve0,
            len: ve0.len(),
        }
    }
}
impl<'a> EngineArch<(&'a Member<Position>, &'a dyn UpdatePosition)> for update_position1<'a> {
    fn remove(&self, mut index: usize) {
        if index < self.ve0.len() {
            self.rve0.write().insert(index);
            return;
        };
        index -= self.ve0.len();
        eprintln!(
            "Warning: index of out of {} is out of bounds",
            "update_position"
        );
    }
    fn len(&self) -> usize {
        self.len
    }
    fn get_item(&self, mut index: usize) -> Option<(&'a Member<Position>, &'a dyn UpdatePosition)> {
        if index < self.ve0.len() {
            return Some((&self.ve0[index].1, &self.ve0[index].0));
        };
        index -= self.ve0.len();
        None
    }
}
#[derive(Copy, Clone)]
pub struct update_2d_positions0<'a> {
    ve0: &'a Vec<(LockedRef<Camera2D>, Member<Position>)>,
    rve0: &'a RwLock<HashSet<usize>>,
    len: usize,
}
impl<'a> update_2d_positions0<'a> {
    pub fn new(
        ve0: &'a Vec<(LockedRef<Camera2D>, Member<Position>)>,
        rve0: &'a RwLock<HashSet<usize>>,
    ) -> Self {
        update_2d_positions0 {
            ve0,
            rve0,
            len: ve0.len(),
        }
    }
}
impl<'a> EngineArch<(&'a Member<Position>, &'a LockedRef<Camera2D>)> for update_2d_positions0<'a> {
    fn remove(&self, mut index: usize) {
        if index < self.ve0.len() {
            self.rve0.write().insert(index);
            return;
        };
        index -= self.ve0.len();
        eprintln!(
            "Warning: index of out of {} is out of bounds",
            "update_2d_positions"
        );
    }
    fn len(&self) -> usize {
        self.len
    }
    fn get_item(
        &self,
        mut index: usize,
    ) -> Option<(&'a Member<Position>, &'a LockedRef<Camera2D>)> {
        if index < self.ve0.len() {
            return Some((&self.ve0[index].1, &self.ve0[index].0));
        };
        index -= self.ve0.len();
        None
    }
}
