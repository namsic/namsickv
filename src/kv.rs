use std::collections::HashSet;
use std::sync::{Condvar, Mutex};

use super::storage::{Batch, Snapshot, Storage};

pub struct Kv {
    storage: Storage,
    held: Mutex<HashSet<Vec<u8>>>,
    released: Condvar,
}

impl Kv {
    pub fn new() -> Self {
        Self {
            storage: Storage::new(),
            held: Mutex::new(HashSet::new()),
            released: Condvar::new(),
        }
    }

    pub fn lock(&self, name: &[u8]) -> Guard<'_> {
        let mut held = self.held.lock().unwrap();
        while held.contains(name) {
            held = self.released.wait(held).unwrap();
        }
        held.insert(name.to_vec());
        Guard {
            kv: self,
            name: name.to_vec(),
        }
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        self.storage.snapshot()
    }

    pub fn write(&self, batch: &Batch) {
        self.storage.write(batch);
    }
}

impl Default for Kv {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Guard<'a> {
    kv: &'a Kv,
    name: Vec<u8>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.kv.held.lock().unwrap().remove(&self.name);
        self.kv.released.notify_all();
    }
}
