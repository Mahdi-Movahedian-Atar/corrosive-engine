use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Used for a locked component.
/// These components can be written to but cannot be referenced.
#[derive(Debug)]
pub struct Locked<T> {
    pub value: RwLock<T>,
}
impl<T> Locked<T> {
    /// Creates a new Locked Components.
    pub fn new(value: T) -> Locked<T> {
        Locked {
            value: RwLock::new(value),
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
}
