<p align="center">
  <img src="media/liminal-state-layers.png" alt="A hummingbird with overlapping pending wing positions" width="260">
</p>

# Liminal

> Reactive Rust state with transactional intent.

> One reality. Many intentions.

Liminal keeps ordinary committed data separate from pending annotations. Its `.draft()` view returns the most recently annotated pending value, falling back to the committed value when no pending annotations remain.

## Getting started

```toml
[dependencies]
liminal = "0.1"
```

```rust
use liminal::{Op, State};

let state = State::new(30_u64);
let a = state.process();
let b = state.process();

state.model.annotate(a, 31);
state.model.annotate(b, 32);

assert_eq!(state.model.get(), 30);
assert_eq!(state.model.draft(), 32);

state.model.commit(b);
assert_eq!(state.model.get(), 32);
assert_eq!(state.model.draft(), 31);
```

## The Leptos example

The cats example uses a `Model` struct and the exported `use_store` hook to make the two views visible. The pending annotation is attached to the actual model value being changed:

```bash
rustup target add wasm32-unknown-unknown
cargo check --example cats --features leptos
```

The example renders committed cats and draft cats separately. Clicking **Annotate a cat** marks the new `Pip` item as pending; **Settle annotation** commits that actual item.

## Resolution order

| Action | Committed | `.draft()` | Pending |
| --- | ---: | ---: | --- |
| Initial state | 30 | 30 | — |
| A annotates 31 | 30 | 31 | A |
| B annotates 32 | 30 | 32 | A, B |
| B resolves to 32 | 32 | 31 | A |
| A rolls back | 32 | 32 | — |

Notice that `.draft()` returns 31 after B resolves because A is still pending, even though the committed value is now 32.

## API

```rust
state.model.get();                 // committed value
state.model.draft();               // latest pending or committed
state.model.draft_for(process);    // process-specific pending value
state.model.pending();             // any outstanding annotations
state.model.pending_count();       // number of outstanding annotations
state.model.is(Op::Update);         // any pending update
state.model.commit(process);       // resolve an annotation
state.model.rollback(process);     // remove an annotation

state.model.annotate(process, value);                    // defaults to Update
state.model.annotate_with(process, value, Op::Replace);  // explicit operation

// The Leptos adapter exports committed, draft, and pending as signals.
let store = liminal::use_store(Model { cats: vec![] });
store.draft.get();                 // reactive Leptos signal
```

The registry is an ordered `IndexMap<ProcessId, Annotation<T>>`. When a process annotates the same field again, its entry is removed and reinserted, so ordering reflects the latest annotation rather than process creation time.

## About

Liminal is a small Rust exploration of typed, reactive annotation state for optimistic UI and overlapping asynchronous work.

### Topics

`rust` `leptos` `state-management` `optimistic-updates` `reactive` `transactions`

### License

MIT

