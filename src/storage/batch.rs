use super::key::ValueKind;

pub struct Batch {
    ops: Vec<(Vec<u8>, ValueKind, Vec<u8>)>,
}

impl Batch {
    pub fn new() -> Self {
        Self { ops: Vec::new() }
    }

    pub fn put(&mut self, user_key: &[u8], value: &[u8]) {
        self.ops
            .push((user_key.to_vec(), ValueKind::Put, value.to_vec()));
    }

    pub fn delete(&mut self, user_key: &[u8]) {
        self.ops
            .push((user_key.to_vec(), ValueKind::Delete, Vec::new()));
    }

    pub fn len(&self) -> usize {
        self.ops.len()
    }

    pub fn ops(&self) -> impl Iterator<Item = (&[u8], ValueKind, &[u8])> {
        self.ops
            .iter()
            .map(|(user_key, kind, value)| (user_key.as_slice(), *kind, value.as_slice()))
    }
}
