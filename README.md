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
use leptos::prelude::*;
use liminal::use_store;

#[component]
fn App() -> impl IntoView {
    let store = use_store(30_u64);
    let a = store.transaction();
    let b = store.transaction();

    a.clone().annotate(31);
    b.clone().annotate(32);

    assert_eq!(store.committed.get(), 30);
    assert_eq!(store.draft.get(), 32);

    b.commit();
    assert_eq!(store.committed.get(), 32);
    assert_eq!(store.draft.get(), 31);

    view! { <p>{move || store.draft.get()}</p> }
}
```

The Leptos store is the primary API. It exposes committed, draft, and pending values as signals while keeping mutations behind the store:

```bash
rustup target add wasm32-unknown-unknown
cargo check --example cats
```

The cats model is a normal Rust struct. Clicking **Annotate a cat** marks the new `Pip` item as pending; **Settle annotation** commits that actual item.

```rust
let store = liminal::use_store(Model { cats: vec![] });
let transaction = store.transaction();

transaction.clone().annotate(Model { cats: vec![Cat { name: "Pip" }] });
store.draft.get();    // reactive pending value
transaction.commit(); // committed value changes and signals refresh
```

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
store.committed.get();                                  // committed signal
store.draft.get();                                      // latest pending signal
store.pending.get();                                    // any pending annotation
let transaction = store.transaction();
transaction.clone().annotate(value);                    // defaults to Update
transaction.clone().annotate_with(value, Op::Replace);  // explicit operation
transaction.clone().commit();                           // resolve an annotation
transaction.rollback();                                 // remove an annotation
```

The registry is an ordered `IndexMap<ProcessId, Annotation<T>>`. When a process annotates the same field again, its entry is removed and reinserted, so ordering reflects the latest annotation rather than process creation time.

## About

Liminal is a small Rust exploration of typed, reactive annotation state for optimistic UI and overlapping asynchronous work.

### Topics

`rust` `leptos` `state-management` `optimistic-updates` `reactive` `transactions`

### License

MIT

