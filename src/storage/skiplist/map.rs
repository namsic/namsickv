use super::super::key::InternalKey;
use super::{
    MAX_HEIGHT,
    arena::{Arena, Link, Node},
    random,
};

#[derive(Clone, Copy)]
struct Step<'a> {
    link: &'a Link,
    next: Option<Node<'a>>,
}

type Path<'a> = [Step<'a>; MAX_HEIGHT];

#[derive(Clone, Copy)]
enum Target<'a> {
    Key(InternalKey<'a>),
    UserKey(&'a [u8]),
}

pub struct SkipList {
    head: [Link; MAX_HEIGHT],
    arena: Arena,
}

impl SkipList {
    pub fn new() -> Self {
        Self {
            head: [const { Link::null() }; MAX_HEIGHT],
            arena: Arena::new(),
        }
    }

    pub fn held_bytes(&self) -> usize {
        self.arena.held()
    }

    pub fn add(&self, key: InternalKey<'_>, value: &[u8]) {
        let node = self.arena.alloc(key, value, random::height(MAX_HEIGHT));
        let mut path = self.find(Target::Key(key));

        for level in 0..node.links().len() {
            loop {
                let step = path[level];
                if level == 0
                    && let Some(next) = step.next
                {
                    assert_ne!(next.key(), key);
                }
                node.links()[level].set(step.next);
                if step.link.compare_set(step.next, node) {
                    break;
                }
                path = self.find(Target::Key(key));
            }
        }
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter {
            next: self.head[0].get(),
        }
    }

    pub fn seek(&self, user_key: &[u8]) -> Iter<'_> {
        Iter {
            next: self.find(Target::UserKey(user_key))[0].next,
        }
    }

    fn find(&self, target: Target<'_>) -> Path<'_> {
        let mut path = [Step {
            link: &self.head[0],
            next: None,
        }; MAX_HEIGHT];
        let mut links: &[Link] = &self.head;

        for level in (0..MAX_HEIGHT).rev() {
            let next = loop {
                let Some(node) = links[level].get() else {
                    break None;
                };
                let reached = match target {
                    Target::Key(key) => node.key() >= key,
                    Target::UserKey(user_key) => node.key().user_key() >= user_key,
                };
                if reached {
                    break Some(node);
                }
                links = node.links();
            };
            path[level] = Step {
                link: &links[level],
                next,
            };
        }

        path
    }
}

impl Default for SkipList {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Iter<'a> {
    next: Option<Node<'a>>,
}

impl<'a> Iterator for Iter<'a> {
    type Item = (InternalKey<'a>, &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.next?;
        self.next = node.links()[0].get();
        Some((node.key(), node.value()))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::key::ValueKind;
    use super::*;

    fn entries() -> [(InternalKey<'static>, &'static [u8]); 6] {
        [
            (InternalKey::new(b"b", 1, ValueKind::Put), b"b1"),
            (InternalKey::new(b"a", 2, ValueKind::Put), b"a2"),
            (InternalKey::new(b"a", 5, ValueKind::Delete), b""),
            (InternalKey::new(b"", 7, ValueKind::Put), b""),
            (InternalKey::new(b"c", 3, ValueKind::Put), b"c3"),
            (InternalKey::new(b"a", 1, ValueKind::Put), b"a1"),
        ]
    }

    #[test]
    fn iter_yields_every_entry_in_key_order() {
        let skiplist = SkipList::new();
        let mut entries = entries();
        for (key, value) in entries {
            skiplist.add(key, value);
        }
        entries.sort_by_key(|&(key, _)| key);

        assert_eq!(skiplist.iter().collect::<Vec<_>>(), entries);
    }

    #[test]
    fn seek_starts_at_first_user_key_at_least_target() {
        let skiplist = SkipList::new();
        for (key, value) in entries() {
            skiplist.add(key, value);
        }

        for (target, first) in [
            (
                &b"a"[..],
                Some(InternalKey::new(b"a", 5, ValueKind::Delete)),
            ),
            (b"aa", Some(InternalKey::new(b"b", 1, ValueKind::Put))),
            (b"d", None),
        ] {
            let start = skiplist.seek(target).next().map(|(key, _)| key);
            assert_eq!(start, first);
        }
    }

    #[test]
    fn add_many_and_large_entries_keeps_them_all() {
        let skiplist = SkipList::new();
        let user_keys: Vec<_> = (0..200).map(|i| format!("{i:03}")).collect();
        let small = vec![1; 4 << 10];
        let large = vec![2; 1 << 20];
        for (seq, user_key) in (1..).zip(&user_keys) {
            let value = if seq == 100 { &large } else { &small };
            skiplist.add(
                InternalKey::new(user_key.as_bytes(), seq, ValueKind::Put),
                value,
            );
        }

        let entries: Vec<_> = skiplist.iter().collect();
        assert_eq!(entries.len(), user_keys.len());
        for ((key, value), (seq, user_key)) in entries.into_iter().zip((1..).zip(&user_keys)) {
            assert_eq!(
                key,
                InternalKey::new(user_key.as_bytes(), seq, ValueKind::Put)
            );
            assert_eq!(value, if seq == 100 { &large[..] } else { &small[..] });
        }
    }

    #[test]
    fn held_bytes_covers_every_entry_added() {
        let skiplist = SkipList::new();
        let mut added = 0;
        for (key, value) in entries() {
            skiplist.add(key, value);
            added += key.user_key().len() + value.len();
        }
        let large = vec![0; 1 << 20];
        skiplist.add(InternalKey::new(b"large", 9, ValueKind::Put), &large);
        added += b"large".len() + large.len();

        assert!(skiplist.held_bytes() >= added);
    }
}
