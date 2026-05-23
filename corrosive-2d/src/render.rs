use corrosive_ecs_renderer_backend::wgpu::{Buffer, RenderPass};
use std::cmp::Ordering;
use std::sync::RwLock;

pub static VIEW_MATRIX_BUFFER: RwLock<Option<Buffer>> = RwLock::new(None);
pub static PROJECTION_MATRIX_BUFFER: RwLock<Option<Buffer>> = RwLock::new(None);
pub static RENDERABLE_OBJECTS: RwLock<SortedTraitVector<dyn RenderObject>> =
    RwLock::new(SortedTraitVector {
        items: vec![],
        next_id: 0,
    });
pub trait RenderObject: Send + Sync {
    fn depth(&self) -> f32;
    fn set_depth(&mut self, depth: f32);
    fn draw(&self, render_pass: &mut RenderPass);
    fn name(&self) -> &str;
}

// Sorted vector with ID assignment
pub struct SortedTraitVector<T: ?Sized + RenderObject> {
    items: Vec<(u64, Box<T>)>, // (id, trait object)
    next_id: u64,
}

impl<T: ?Sized + RenderObject> SortedTraitVector<T> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
        }
    }

    // Insert with automatic sorting by depth
    pub fn insert(&mut self, item: Box<T>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let depth = item.depth();
        let insert_pos = self
            .items
            .binary_search_by(|(_, existing)| {
                existing
                    .depth()
                    .partial_cmp(&depth)
                    .unwrap_or(Ordering::Equal)
            })
            .unwrap_or_else(|pos| pos);

        self.items.insert(insert_pos, (id, item));
        id
    }

    // Get by ID
    pub fn get(&self, id: u64) -> Option<&T> {
        self.items
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, item)| item.as_ref())
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut T> {
        self.items
            .iter_mut()
            .find(|(i, _)| *i == id)
            .map(|(_, item)| item.as_mut())
    }

    // Remove by ID
    pub fn remove(&mut self, id: u64) -> Option<Box<T>> {
        let pos = self.items.iter().position(|(i, _)| *i == id);
        pos.map(|p| self.items.remove(p).1)
    }

    // Update depth and re-sort
    pub fn update_depth(&mut self, id: u64) -> bool {
        if let Some(pos) = self.items.iter().position(|(i, _)| *i == id) {
            let item = self.items.remove(pos);
            let depth = item.1.depth();
            let new_pos = self
                .items
                .binary_search_by(|(_, existing)| {
                    existing
                        .depth()
                        .partial_cmp(&depth)
                        .unwrap_or(Ordering::Equal)
                })
                .unwrap_or_else(|pos| pos);
            self.items.insert(new_pos, item);
            true
        } else {
            false
        }
    }

    // Iterate in sorted order
    pub fn iter(&self) -> impl Iterator<Item = (u64, &T)> {
        self.items.iter().map(|(id, item)| (*id, item.as_ref()))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (u64, &mut T)> {
        self.items.iter_mut().map(|(id, item)| (*id, item.as_mut()))
    }

    // Get all IDs
    pub fn ids(&self) -> Vec<u64> {
        self.items.iter().map(|(id, _)| *id).collect()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
