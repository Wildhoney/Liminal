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

#[derive(Clone)]
struct Model {
    age: u64,
}

#[component]
fn App() -> impl IntoView {
    let store = use_store(Model { age: 30 });
    let a = store.produce(|draft| draft.age = 31);
    let b = store.produce(|draft| draft.age = 32);

    assert_eq!(store.model().age, 30);
    assert_eq!(store.draft().age, 32);

    b.commit();
    assert_eq!(store.model().age, 32);
    assert_eq!(store.draft().age, 31);

    view! { <p>{move || store.draft().age}</p> }
}
```

The Leptos store is the primary API. It exposes committed, draft, and pending values as signals while keeping mutations behind the store:

```bash
rustup target add wasm32-unknown-unknown
cargo check --example cats
```

The cats model is a normal Rust struct. Clicking **Add Pip** calls `produce_with` and adds the new item as a pending annotation; the button is disabled while that annotation is pending. **Settle annotation** commits it and re-enables the action.

```rust
let store = liminal::use_store(Model { cats: vec![] });
let transaction = store.produce(|draft| {
    draft.cats.push(Cat { name: "Pip" });
});

store.draft();        // reactive pending value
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
store.model();                                          // committed value
store.draft();                                          // latest pending value
store.pending();                                        // any pending annotation
let transaction = store.produce(|draft| { /* mutate the model */ });
let replacement = store.produce_with(Op::Replace, |draft| { /* mutate the model */ });
transaction.commit();                                   // resolve an annotation
replacement.rollback();                                 // remove an annotation
```

The registry is an ordered `IndexMap<ProcessId, Annotation<T>>`. When a process annotates the same field again, its entry is removed and reinserted, so ordering reflects the latest annotation rather than process creation time.

## About

Liminal is a small Rust exploration of typed, reactive annotation state for optimistic UI and overlapping asynchronous work.

### Topics

`rust` `leptos` `state-management` `optimistic-updates` `reactive` `transactions`

### License

MIT

