use std::{cmp::Ordering, fmt};

const MAX_SEQ: u64 = (1 << 56) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueKind {
    Delete = 0,
    Put = 1,
}

impl ValueKind {
    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Delete),
            1 => Some(Self::Put),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct InternalKey<'a> {
    user_key: &'a [u8],
    trailer: u64,
}

impl<'a> InternalKey<'a> {
    pub fn new(user_key: &'a [u8], seq: u64, kind: ValueKind) -> Self {
        assert!(seq <= MAX_SEQ, "seq {seq} is past the largest, {MAX_SEQ}");
        Self {
            user_key,
            trailer: seq << 8 | kind as u64,
        }
    }

    pub fn decode(encoded: &'a [u8]) -> Self {
        let (user_key, trailer) = encoded
            .split_last_chunk()
            .expect("encoded key is shorter than its own trailer");
        let trailer = u64::from_le_bytes(*trailer);
        assert!(
            ValueKind::from_byte(trailer as u8).is_some(),
            "encoded key has an unknown kind"
        );

        Self { user_key, trailer }
    }

    pub fn encode_to(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(self.user_key);
        buf.extend_from_slice(&self.trailer.to_le_bytes());
    }

    pub fn user_key(&self) -> &'a [u8] {
        self.user_key
    }

    pub fn seq(&self) -> u64 {
        self.trailer >> 8
    }

    pub fn kind(&self) -> ValueKind {
        ValueKind::from_byte(self.trailer as u8)
            .expect("the kind was checked when the key was built")
    }
}

impl Ord for InternalKey<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.user_key
            .cmp(other.user_key)
            .then_with(|| other.trailer.cmp(&self.trailer))
    }
}

impl PartialOrd for InternalKey<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Debug for InternalKey<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}@{}:{:?}",
            self.user_key.escape_ascii(),
            self.seq(),
            self.kind()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(key: InternalKey<'_>) -> Vec<u8> {
        let mut buf = Vec::new();
        key.encode_to(&mut buf);
        buf
    }

    #[test]
    fn new_keeps_parts() {
        for (user_key, seq, kind) in [
            (&b""[..], 7, ValueKind::Put),
            (b"user", 0, ValueKind::Put),
            (b"user", MAX_SEQ, ValueKind::Put),
            (b"user", 7, ValueKind::Put),
            (b"user", 7, ValueKind::Delete),
        ] {
            let key = InternalKey::new(user_key, seq, kind);

            assert_eq!(key.user_key(), user_key);
            assert_eq!(key.seq(), seq);
            assert_eq!(key.kind(), kind);
        }
    }

    #[test]
    fn decode_encoded_roundtrips() {
        for (user_key, seq, kind) in [
            (&b""[..], 7, ValueKind::Put),
            (b"user", 0, ValueKind::Put),
            (b"user", MAX_SEQ, ValueKind::Put),
            (b"user", 7, ValueKind::Put),
            (b"user", 7, ValueKind::Delete),
        ] {
            let bytes = encoded(InternalKey::new(user_key, seq, kind));
            let decoded = InternalKey::decode(&bytes);

            assert_eq!(decoded.user_key(), user_key);
            assert_eq!(decoded.seq(), seq);
            assert_eq!(decoded.kind(), kind);
        }
    }
    #[test]
    fn cmp_orders_by_user_key_then_newer_seq() {
        for (first, second) in [
            (
                InternalKey::new(b"a", 0, ValueKind::Put),
                InternalKey::new(b"b", MAX_SEQ, ValueKind::Put),
            ),
            (
                InternalKey::new(b"aa", 0, ValueKind::Put),
                InternalKey::new(b"b", 0, ValueKind::Put),
            ),
            (
                InternalKey::new(b"ab", 0, ValueKind::Put),
                InternalKey::new(b"ab\0", 0, ValueKind::Put),
            ),
            (
                InternalKey::new(b"a", 9, ValueKind::Put),
                InternalKey::new(b"a", 1, ValueKind::Put),
            ),
        ] {
            assert!(first < second, "{first:?} should sort before {second:?}");
        }
    }
}
