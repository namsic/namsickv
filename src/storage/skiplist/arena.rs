use std::{
    marker::PhantomData,
    mem::MaybeUninit,
    ptr::{self, NonNull},
    slice,
    sync::atomic::{AtomicPtr, AtomicUsize, Ordering},
};

use super::MAX_HEIGHT;
use crate::storage::key::{InternalKey, ValueKind};

struct Header {
    links: [Link; MAX_HEIGHT],
    seq: u64,
    user_key_len: u32,
    value_len: u32,
    height: u8,
    kind: ValueKind,
}

pub struct Link(AtomicPtr<Header>);

impl Link {
    pub const fn null() -> Self {
        Self(AtomicPtr::new(ptr::null_mut()))
    }

    pub fn get(&self) -> Option<Node<'_>> {
        let header = NonNull::new(self.0.load(Ordering::Acquire))?;
        Some(Node {
            header,
            arena: PhantomData,
        })
    }

    pub fn set(&self, node: Option<Node<'_>>) {
        self.0.store(Self::as_ptr(node), Ordering::Release);
    }

    pub fn compare_set(&self, expected: Option<Node<'_>>, node: Node<'_>) -> bool {
        self.0
            .compare_exchange(
                Self::as_ptr(expected),
                node.header.as_ptr(),
                Ordering::Release,
                Ordering::Relaxed,
            )
            .is_ok()
    }

    fn as_ptr(node: Option<Node<'_>>) -> *mut Header {
        match node {
            Some(node) => node.header.as_ptr(),
            None => ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Node<'a> {
    header: NonNull<Header>,
    arena: PhantomData<&'a Arena>,
}

impl<'a> Node<'a> {
    pub fn links(self) -> &'a [Link] {
        let header = self.header();
        &header.links[..usize::from(header.height)]
    }

    pub fn key(self) -> InternalKey<'a> {
        let header = self.header();
        let (user_key, _) = self.user_key_and_value();
        InternalKey::new(user_key, header.seq, header.kind)
    }

    pub fn value(self) -> &'a [u8] {
        let (_, value) = self.user_key_and_value();
        value
    }

    fn header(self) -> &'a Header {
        // SAFETY: `alloc` wrote the header before handing out the `Node`.
        unsafe { self.header.as_ref() }
    }

    fn user_key_and_value(self) -> (&'a [u8], &'a [u8]) {
        let header = self.header();
        let user_key_len = header.user_key_len as usize;
        let value_len = header.value_len as usize;
        // SAFETY: `alloc` wrote the user key and the value after the header.
        let bytes = unsafe {
            let bytes = self.header.add(1).cast::<u8>();
            slice::from_raw_parts(bytes.as_ptr(), user_key_len + value_len)
        };
        bytes.split_at(user_key_len)
    }
}

pub struct Arena {
    buffer: NonNull<[MaybeUninit<Header>]>,
    used: AtomicUsize,
}

// SAFETY: The arena owns `buffer` exclusively.
unsafe impl Send for Arena {}

// SAFETY: `alloc` writes only bytes reserved for it, and a node changes after
// that only through its atomic links.
unsafe impl Sync for Arena {}

impl Arena {
    pub fn new(capacity: usize) -> Self {
        let buffer = Box::new_uninit_slice(capacity / size_of::<Header>());
        Self {
            buffer: NonNull::from(Box::leak(buffer)),
            used: AtomicUsize::new(0),
        }
    }

    pub fn alloc(&self, key: InternalKey<'_>, value: &[u8], height: usize) -> Node<'_> {
        let header = Header {
            links: [const { Link::null() }; MAX_HEIGHT],
            seq: key.seq(),
            user_key_len: key.user_key().len() as u32,
            value_len: value.len() as u32,
            height: height as u8,
            kind: key.kind(),
        };
        let user_key_len = header.user_key_len as usize;
        let value_len = header.value_len as usize;
        let size = size_of::<Header>() + user_key_len + value_len;
        let capacity = self.buffer.len() * size_of::<Header>();
        let mut start = 0;
        let reserved = self
            .used
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                start = used.next_multiple_of(align_of::<Header>());
                let end = start + size;
                if end <= capacity { Some(end) } else { None }
            });
        if reserved.is_err() {
            panic!("the node does not fit in the arena's remaining capacity");
        }

        // SAFETY: `used` reserved `start..start + size` of the buffer for this call alone.
        let (node, bytes) = unsafe {
            let node = self.buffer.cast::<Header>().byte_add(start);
            node.write(header);
            let bytes = node.add(1).cast::<MaybeUninit<u8>>();
            (
                node,
                slice::from_raw_parts_mut(bytes.as_ptr(), user_key_len + value_len),
            )
        };
        let (user_key_bytes, value_bytes) = bytes.split_at_mut(user_key_len);
        user_key_bytes.write_copy_of_slice(key.user_key());
        value_bytes.write_copy_of_slice(value);

        Node {
            header: node,
            arena: PhantomData,
        }
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        // SAFETY: `buffer` came from `Box::leak` in `new`.
        drop(unsafe { Box::from_raw(self.buffer.as_ptr()) });
    }
}
