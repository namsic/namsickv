mod batch;
mod key;
mod skiplist;

use std::mem;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};

pub use batch::Batch;
use key::{InternalKey, ValueKind};
use skiplist::SkipList;

pub struct Storage {
    state: Mutex<State>,
    skiplist: SkipList,
}

struct State {
    next_seq: u64,
    visible_seq: u64,
    last_published: Receiver<()>,
}

impl Storage {
    pub fn new() -> Self {
        let (published_tx, published_rx) = mpsc::channel();
        published_tx.send(()).unwrap();
        Self {
            state: Mutex::new(State {
                next_seq: 0,
                visible_seq: 0,
                last_published: published_rx,
            }),
            skiplist: SkipList::new(),
        }
    }

    pub fn write(&self, batch: &Batch) {
        if batch.len() == 0 {
            return;
        }
        let (published_tx, published_rx) = mpsc::channel();
        let (first_seq, previous) = {
            let mut state = self.state.lock().unwrap();
            let first_seq = state.next_seq;
            state.next_seq += batch.len() as u64;
            (
                first_seq,
                mem::replace(&mut state.last_published, published_rx),
            )
        };
        for ((user_key, kind, value), seq) in batch.ops().zip(first_seq..) {
            self.skiplist
                .add(InternalKey::new(user_key, seq, kind), value);
        }
        previous.recv().unwrap();
        self.state.lock().unwrap().visible_seq = first_seq + batch.len() as u64;
        published_tx.send(()).unwrap();
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            storage: self,
            visible_seq: self.state.lock().unwrap().visible_seq,
        }
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Snapshot<'a> {
    storage: &'a Storage,
    visible_seq: u64,
}

impl<'a> Snapshot<'a> {
    pub fn get(&self, user_key: &[u8]) -> Option<Vec<u8>> {
        let (found_key, value) = self.seek(user_key).next()?;
        (found_key == user_key).then_some(value)
    }

    pub fn iter(&self) -> Iter<'a> {
        self.entries(self.storage.skiplist.iter())
    }

    pub fn seek(&self, start: &[u8]) -> Iter<'a> {
        self.entries(self.storage.skiplist.seek(start))
    }

    fn entries(&self, entries: skiplist::Iter<'a>) -> Iter<'a> {
        Iter {
            entries,
            visible_seq: self.visible_seq,
            last_user_key: None,
        }
    }
}

pub struct Iter<'a> {
    entries: skiplist::Iter<'a>,
    visible_seq: u64,
    last_user_key: Option<&'a [u8]>,
}

impl Iterator for Iter<'_> {
    type Item = (Vec<u8>, Vec<u8>);

    fn next(&mut self) -> Option<Self::Item> {
        for (key, value) in self.entries.by_ref() {
            if key.seq() >= self.visible_seq || self.last_user_key == Some(key.user_key()) {
                continue;
            }
            self.last_user_key = Some(key.user_key());
            if key.kind() == ValueKind::Put {
                return Some((key.user_key().to_vec(), value.to_vec()));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(entries: &[(&[u8], &[u8])]) -> Vec<(Vec<u8>, Vec<u8>)> {
        entries
            .iter()
            .map(|(user_key, value)| (user_key.to_vec(), value.to_vec()))
            .collect()
    }

    #[test]
    fn get_returns_newest_version() {
        let storage = Storage::new();
        let mut first = Batch::new();
        first.put(b"a", b"a1");
        storage.write(&first);
        let mut second = Batch::new();
        second.put(b"a", b"a2");
        storage.write(&second);

        assert_eq!(storage.snapshot().get(b"a"), Some(b"a2".to_vec()));
    }

    #[test]
    fn get_deleted_key_returns_none() {
        let storage = Storage::new();
        let mut first = Batch::new();
        first.put(b"a", b"a1");
        first.put(b"b", b"b1");
        storage.write(&first);
        let mut second = Batch::new();
        second.delete(b"a");
        storage.write(&second);

        assert_eq!(storage.snapshot().get(b"a"), None);
    }

    #[test]
    fn get_absent_key_returns_none() {
        let storage = Storage::new();
        let mut batch = Batch::new();
        batch.put(b"b", b"b1");
        storage.write(&batch);

        assert_eq!(storage.snapshot().get(b"a"), None);
    }

    #[test]
    fn iter_yields_newest_version_of_each_key_in_key_order() {
        let storage = Storage::new();
        let mut first = Batch::new();
        first.put(b"c", b"c1");
        first.put(b"a", b"a1");
        first.put(b"b", b"b1");
        storage.write(&first);
        let mut second = Batch::new();
        second.put(b"b", b"b2");
        storage.write(&second);

        let read: Vec<_> = storage.snapshot().iter().collect();

        assert_eq!(read, pairs(&[(b"a", b"a1"), (b"b", b"b2"), (b"c", b"c1")]));
    }

    #[test]
    fn seek_starts_at_first_key_at_least_target() {
        let storage = Storage::new();
        let mut batch = Batch::new();
        batch.put(b"a", b"a1");
        batch.put(b"b", b"b1");
        batch.put(b"c", b"c1");
        storage.write(&batch);
        let snapshot = storage.snapshot();

        let from_present: Vec<_> = snapshot.seek(b"b").collect();
        let from_absent: Vec<_> = snapshot.seek(b"bb").collect();

        assert_eq!(from_present, pairs(&[(b"b", b"b1"), (b"c", b"c1")]));
        assert_eq!(from_absent, pairs(&[(b"c", b"c1")]));
    }

    #[test]
    fn iter_deleted_key_skips_it() {
        let storage = Storage::new();
        let mut first = Batch::new();
        first.put(b"a", b"a1");
        first.put(b"b", b"b1");
        storage.write(&first);
        let mut second = Batch::new();
        second.delete(b"a");
        storage.write(&second);

        let read: Vec<_> = storage.snapshot().iter().collect();

        assert_eq!(read, pairs(&[(b"b", b"b1")]));
    }

    #[test]
    fn iter_key_repeated_in_batch_yields_last_operation() {
        let storage = Storage::new();
        let mut batch = Batch::new();
        batch.put(b"a", b"a1");
        batch.delete(b"a");
        batch.put(b"b", b"b1");
        batch.delete(b"b");
        batch.put(b"b", b"b2");
        storage.write(&batch);

        let read: Vec<_> = storage.snapshot().iter().collect();

        assert_eq!(read, pairs(&[(b"b", b"b2")]));
    }

    #[test]
    fn iter_write_after_snapshot_is_not_seen() {
        let storage = Storage::new();
        let mut first = Batch::new();
        first.put(b"a", b"a1");
        first.put(b"c", b"c1");
        storage.write(&first);

        let snapshot = storage.snapshot();
        let mut second = Batch::new();
        second.put(b"a", b"a2");
        second.put(b"b", b"b1");
        second.delete(b"c");
        storage.write(&second);

        assert_eq!(
            snapshot.iter().collect::<Vec<_>>(),
            pairs(&[(b"a", b"a1"), (b"c", b"c1")])
        );
    }
}
