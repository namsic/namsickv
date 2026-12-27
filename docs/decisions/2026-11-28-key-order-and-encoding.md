# Key order, encoding and seek

Decided 2026-11-28 by the owner ("pebble 따라가 보자", "둘 다 pebble 따라가"), on Claude's recommendation.

## Decision

- Seek takes a user key only; versions newer than a reader's snapshot are skipped above the skiplist.
- The trailer is `seq << 8 | kind`; `seq` is at most `2^56 - 1`.
- Keys order by user key, then by trailer descending.
- On disk a key is its user key followed by the trailer in 8 bytes little-endian.
- `Delete` is kind 0 and `Put` is kind 1.

## Alternatives

- Seek by (user key, `seq`): saves only stepping past newer versions of the first key of a scan with an old snapshot.
  It would pay off for frequent point lookups at old snapshots, which nothing does.
- The previous design: `seq` as 8 bytes big-endian plus a kind byte, with ordering that ignored kind.
  It required callers never to create two keys with the same user key and `seq` but different kinds; ordering by the trailer removes that rule.

## Evidence

- `~/dev/pebble/internal/base/internal.go`: `MakeTrailer` (279), `InternalCompare` (431), `InternalKey.Encode` (441), kinds (97-98).
- Why Pebble was followed beyond the two points above was not recorded.

## Revisit when

- A feature needs point lookups at old snapshots.
