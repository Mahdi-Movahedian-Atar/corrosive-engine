use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::sync::Arc;

/// Used for singleton objects.
/// Can be used as a task input.
/// T Must implement the `Default` trait.
#[derive(Debug)]
pub struct Res<T: Default> {
    pub value: Arc<RwLock<T>>,
}
impl<T: Default> Res<T> {
    /// Used by engine to create a Resource.
    pub fn new(value: T) -> Res<T> {
        Res {
            value: Arc::new(RwLock::new(value)),
        }
    }

    /// Returns the result of the read lock of a value.
    pub fn read(&self) -> RwLockReadGuard<'_, T> {
        self.value.read()
    }

    /// Returns the result of the write lock of a value.
    pub fn write(&self) -> RwLockWriteGuard<'_, T> {
        self.value.write()
    }

    ///Clones a resource.
    pub fn clone(&self) -> Res<T> {
        Res {
            value: self.value.clone(),
        }
    }
}
