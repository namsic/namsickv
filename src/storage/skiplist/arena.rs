use std::{
    alloc::{self, Layout},
    marker::{PhantomData, PhantomPinned},
    mem::MaybeUninit,
    pin::Pin,
    ptr::{self, NonNull},
    slice,
    sync::{
        Mutex,
        atomic::{AtomicPtr, AtomicUsize, Ordering},
    },
};

use super::super::key::{InternalKey, ValueKind};
use super::MAX_HEIGHT;

const BLOCK_SIZE: usize = 512 << 10;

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
        unsafe { self.header.as_ref() }
    }

    fn user_key_and_value(self) -> (&'a [u8], &'a [u8]) {
        let header = self.header();
        let user_key_len = header.user_key_len as usize;
        let value_len = header.value_len as usize;
        let bytes = unsafe {
            let bytes = self.header.add(1).cast::<u8>();
            slice::from_raw_parts(bytes.as_ptr(), user_key_len + value_len)
        };
        bytes.split_at(user_key_len)
    }
}

struct Block {
    buffer: NonNull<u8>,
    layout: Layout,
    used: AtomicUsize,
    _pin: PhantomPinned,
}

impl Block {
    fn new(size: usize) -> Pin<Box<Self>> {
        assert!(size > 0);
        let layout = Layout::from_size_align(size, align_of::<Header>()).unwrap();
        let buffer = NonNull::new(unsafe { alloc::alloc(layout) })
            .unwrap_or_else(|| alloc::handle_alloc_error(layout));
        Box::pin(Self {
            buffer,
            layout,
            used: AtomicUsize::new(0),
            _pin: PhantomPinned,
        })
    }

    fn claim(&self, size: usize) -> Option<NonNull<Header>> {
        let capacity = self.layout.size();
        let mut start = 0;
        self.used
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                start = used.next_multiple_of(align_of::<Header>());
                let end = start + size;
                if end <= capacity { Some(end) } else { None }
            })
            .ok()?;
        Some(unsafe { self.buffer.add(start).cast() })
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        unsafe { alloc::dealloc(self.buffer.as_ptr(), self.layout) };
    }
}

pub struct Arena {
    current: AtomicPtr<Block>,
    blocks: Mutex<Vec<Pin<Box<Block>>>>,
    held: AtomicUsize,
}

unsafe impl Send for Arena {}

unsafe impl Sync for Arena {}

impl Arena {
    pub fn new() -> Self {
        Self {
            current: AtomicPtr::new(ptr::null_mut()),
            blocks: Mutex::new(Vec::new()),
            held: AtomicUsize::new(0),
        }
    }

    pub fn held(&self) -> usize {
        self.held.load(Ordering::Relaxed)
    }

    pub fn alloc(&self, key: InternalKey<'_>, value: &[u8], height: usize) -> Node<'_> {
        let header = Header {
            links: [const { Link::null() }; MAX_HEIGHT],
            seq: key.seq(),
            user_key_len: u32::try_from(key.user_key().len()).unwrap(),
            value_len: u32::try_from(value.len()).unwrap(),
            height: height as u8,
            kind: key.kind(),
        };
        let user_key_len = header.user_key_len as usize;
        let value_len = header.value_len as usize;
        let size = size_of::<Header>() + user_key_len + value_len;
        let node = if size > BLOCK_SIZE / 4 {
            let mut blocks = self.blocks.lock().unwrap();
            self.add_block(&mut blocks, size).claim(size).unwrap()
        } else {
            self.claim(size)
        };

        let bytes = unsafe {
            node.write(header);
            let bytes = node.add(1).cast::<MaybeUninit<u8>>();
            slice::from_raw_parts_mut(bytes.as_ptr(), user_key_len + value_len)
        };
        let (user_key_bytes, value_bytes) = bytes.split_at_mut(user_key_len);
        user_key_bytes.write_copy_of_slice(key.user_key());
        value_bytes.write_copy_of_slice(value);

        Node {
            header: node,
            arena: PhantomData,
        }
    }

    fn claim(&self, size: usize) -> NonNull<Header> {
        loop {
            let current = self.current.load(Ordering::Acquire);
            if let Some(block) = unsafe { current.as_ref() }
                && let Some(node) = block.claim(size)
            {
                return node;
            }

            let mut blocks = self.blocks.lock().unwrap();
            if self.current.load(Ordering::Relaxed) == current {
                let block = self.add_block(&mut blocks, BLOCK_SIZE);
                self.current
                    .store(ptr::from_ref(block).cast_mut(), Ordering::Release);
            }
        }
    }

    fn add_block<'a>(&self, blocks: &'a mut Vec<Pin<Box<Block>>>, size: usize) -> &'a Block {
        blocks.push(Block::new(size));
        let block = blocks.last().unwrap();
        self.held.fetch_add(block.layout.size(), Ordering::Relaxed);
        block
    }
}
