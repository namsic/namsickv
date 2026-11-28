# Key contract

This is a working draft.
Items under "Contract" and "Decided" were confirmed by the owner.
Items under "Proposed" are Claude's design judgments that the owner has not confirmed; they are not decisions.
Items under "Open" are not settled.

## Contract

Each item is what a caller of `src/storage/key.rs` relies on, and the named test states it.

1. A key holds a user key, which may be empty, a `seq` from 0 to `2^56 - 1`, and a kind, `Put` or `Delete`, and gives each of them back as given.
   Tests: `new_keeps_parts`, `decode_encoded_roundtrips`.
2. Keys order by user key first, comparing user keys byte by byte with a prefix first.
   Test: `cmp_orders_by_user_key_then_newer_seq`.
3. Keys with the same user key order by `seq`, larger first.
   Test: `cmp_orders_by_user_key_then_newer_seq`.
4. A key turns into bytes, and those bytes decode back to the same key.
   Test: `decode_encoded_roundtrips`.
5. A stored key can be compared with a user key, so a reader can seek to the first version of a user key.
   Versions newer than a reader's snapshot are skipped above the skiplist, as Pebble's `mergingIter` does.
   The user key accessor covered by item 1 is all this needs.
6. `decode` takes exactly one key's encoding.
   It panics on bytes that are too short or carry an unknown kind, and decodes any other bytes as whatever key they encode.
   No test feeds it such bytes, since no caller relies on what happens then.
   Decision: `../decisions/2026-11-28-decode-panic.md`.

## Decided

### Shape

See `../decisions/2026-11-28-key-shape.md`.

- In memory a key is a view of a user key slice and a trailer, not encoded bytes, as Pebble's `InternalKey` is.
- Bytes are produced only when a key is written to disk and parsed only when it is read back.
- There is no owned key type until an operation in the store contract needs one.
- Function names and signatures are provisional until the skiplist, the memtable and the table are written.

### Following Pebble

None of these is part of the contract; no test pins them.

- The trailer is `seq << 8 | kind`, as Pebble's `MakeTrailer` builds it.
- Keys compare by user key, then by trailer descending, as Pebble's `InternalCompare` does.
  The kind therefore breaks a tie in `seq` and equality covers it, which no caller can observe while `Storage` gives every operation its own `seq`.
- On disk a key is its user key followed by the trailer in 8 bytes little-endian, as Pebble's `InternalKey.Encode` writes it.
- `Delete` is kind 0 and `Put` is kind 1, as Pebble numbers `InternalKeyKindDelete` and `InternalKeyKindSet`.

See `../decisions/2026-11-28-key-order-and-encoding.md`.

## Proposed

- Other modules do not interpret a key's encoded bytes.
- The encoding promises no compatibility across versions, although tables store it as is.

## Open

- What `new` does with a `seq` past `2^56 - 1`; it panics now, untested.
- The table documentation has to scope any statement about integer byte order so that it does not cover the bytes inside a user key.
