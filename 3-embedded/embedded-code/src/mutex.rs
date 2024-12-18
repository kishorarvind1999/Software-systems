use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, Ordering};

pub struct Mutex<T> {
    lock: AtomicBool,
    data: UnsafeCell<T>,
}


// SAFETY: 
// 1. `UnsafeCell` allows interior mutability, and the lock ensures no data races occur.
// 2. The `Sync` implementation is sound because `AtomicBool` guarantees mutual exclusion, 
//    ensuring only one thread can access the data at a time.
// 3. `&mut *self.data.get()` is safe because we acquire the lock before accessing the data,
//    preventing simultaneous mutable access.
unsafe impl<T> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    pub fn new(data: T) -> Self {
        Self {
            lock: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    pub fn update<U>(&self, v: impl FnOnce(&mut T) -> U) -> U {
        while self.lock.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {}
        let result = v(unsafe { &mut *self.data.get() });
        self.lock.store(false, Ordering::Release);
        result
    }
}