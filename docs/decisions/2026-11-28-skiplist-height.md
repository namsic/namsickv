# Skiplist height

Decided 2026-11-28 by the owner ("단순한 구현으로").

## Decision

- A node rises one more level with probability 1/4, up to 12 levels.
- Every search starts from the top level.

## Alternatives

- Probability 1/e and 20 levels, as Pebble: about 1.58 links per node against 1.33, in return for slightly fewer comparisons.
  That trade-off is a known result that was recalled, not measured here.
- Tracking the current height and starting searches there: saves passing empty levels, which matters when the maximum height is large.

## Evidence

- 12 levels at 1/4 suit about 4^12 (about 16.7 million) nodes.
- Nothing was measured for this workload.

## Revisit when

- A measurement shows search cost or link memory matters.
