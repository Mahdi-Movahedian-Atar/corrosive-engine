use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::sync::Arc;

/// Used for singleton objects.
/// Can be used as a task input.
/// T Must implement the `Default` trait.
/// Signals can be used as conditions in `corrosive_app_builder!`
#[derive(Debug)]
pub struct State<T: Default> {
    pub value: Arc<RwLock<T>>,
}
impl<T: Default> State<T> {
    /// Used by engine to create a State.
    pub fn new(value: T) -> State<T> {
        State {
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

    ///Clones a State.
    pub fn clone(&self) -> State<T> {
        State {
            value: self.value.clone(),
        }
    }
}
