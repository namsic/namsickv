# Contributing

## Tests

A test states a contract.
Write down what the unit promises, and keep only assertions that read against it.
Coverage is not a reason to keep one.

A test's name states that contract in the shape `<call>_<condition>_<outcome>`.
The call is the API under test, the condition is the input or state the promise depends on, and the outcome is what a caller can observe.
Leave the condition out when the promise has none.
Keep implementation terms out of the name.

## Imports

Inside `storage`, modules import each other with `super::` paths (`super::super::key` from `skiplist/arena.rs`), so that no module depends on where `storage` sits in the crate (owner, 2026-12-05: "super로 해").
