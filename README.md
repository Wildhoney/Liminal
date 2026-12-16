<p align="center">
  <img src="media/liminal-state-layers.png" alt="A hummingbird with overlapping pending wing positions" width="260">
</p>

<h1 align="center">Liminal</h1>

<p align="center"><small>Reactive Rust state with transactional intent.<br>One reality. Many intentions.</small></p>

Liminal keeps ordinary committed data separate from pending annotations. Its `.draft()` view returns the most recently annotated pending value, falling back to the committed value when no pending annotations remain.

## Getting started

```toml
[dependencies]
liminal = "0.1"
```

```rust
use leptos::prelude::*;
use liminal::{Liminal, Op};

#[derive(Clone, PartialEq, Liminal)]
struct Model {
    count: i64,
    date: Option<String>,
}

#[component]
fn App() -> impl IntoView {
    let store = liminal::new(Model {
        count: 0,
        date: None,
    });

    let increment = store.action(liminal::action! {
        model.count += Op::Update(1);
        model.date.update(|date| *date = Some(now()));
        sleep(Duration::from_secs(10)).await;
        model.count.update(|count| *count += 1);
        model.date.update(|date| *date = Some(now()));
    });

    let decrement = store.action(liminal::action! {
        model.count -= Op::Update(1);
        model.date.update(|date| *date = Some(now()));
        sleep(Duration::from_secs(10)).await;
        model.count.update(|count| *count -= 1);
        model.date.update(|date| *date = Some(now()));
    });

    view! {
        <button on:click=decrement disabled=move || store.model().count.pending().get()>
            "-"
        </button>

        <p>
            {move || store.model().count.draft().get()}
            <Show when=move || store.model().count.pending().get()>
                <span class="spinner">"⟳"</span>
            </Show>
        </p>
        <Show when=move || store.model().date.get().is_some()>
            <p>"Last changed: " {move || store.model().date.get().unwrap_or_default()}</p>
        </Show>

        <button on:click=increment disabled=move || store.model().count.pending().get()>
            "+"
        </button>
    }
}
```

The Leptos store is the primary API. It exposes committed, draft, and pending values as signals while keeping mutations behind the store:

```bash
rustup target add wasm32-unknown-unknown
cargo check --example cats
```

The cats model is a normal Rust struct. Clicking **Add Pip** calls `produce_with` and adds the new item as a pending annotation; the button is disabled while that annotation is pending. **Settle annotation** commits it and re-enables the action.

`produce!` always creates its draft when it is called. Do not read a value before an `await` and assign that snapshot later; mutate the current draft instead:

```rust
sleep(Duration::from_secs(10)).await;
liminal::produce!(store, |model| model.name.push('!'));
```

That block observes every update that settled during the sleep. The macro cannot make an arbitrary captured value fresh, so assigning a pre-read `name` is intentionally not the safe form.

```rust
let store = liminal::new(Model { cats: vec![] });
store.produce(|model| {
    model.cats.push(Cat { name: "Pip" });
});

store.draft();        // reactive pending value
store.settle();       // committed value changes and signals refresh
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
store.produce(|draft| { /* mutate the model */ });
store.produce_with(Op::Replace, |draft| { /* mutate the model */ });
store.settle();                                         // resolve the latest annotation
```

The registry is an ordered `IndexMap<ProcessId, Annotation<T>>`. When a process annotates the same field again, its entry is removed and reinserted, so ordering reflects the latest annotation rather than process creation time.

## About

Liminal is a small Rust exploration of typed, reactive annotation state for optimistic UI and overlapping asynchronous work.

### Topics

`rust` `leptos` `state-management` `optimistic-updates` `reactive` `transactions`

### License

MIT

