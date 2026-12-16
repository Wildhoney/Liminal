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
web-sys = { version = "0.3", features = ["console"] }
```

```rust
use leptos::prelude::*;
use liminal::{read, routine, store, Liminal, Op};
use liminal::op;

#[derive(Clone, PartialEq, Liminal)]
struct Model {
    count: i64,
    date: Option<String>,
}

#[component]
fn App() -> impl IntoView {
    let (model, mut action) = store(Model {
        count: 0,
        date: None,
    });

    let increment = action(routine! {
        model.count += Op::Update(1);
        model.date = Some(now());

        sleep(Duration::from_secs(10)).await;

        model.count += 1;
        model.date = Some(now());
    });

    let decrement = action(routine! {
        model.count -= Op::Update(1);
        model.date = Some(now());

        sleep(Duration::from_secs(10)).await;

        model.count -= 1;
        model.date = Some(now());
    });

    let date = read!(model.date);
    Effect::new(move |_| {
        if let Some(date) = date() {
            web_sys::console::log_1(&format!("Liminal date changed: {date}").into());
        }
    });

    view! {
        <div>
            <h1>"Liminal"</h1>
            <small>"One reality. Many intentions."</small>
        </div>

        <button on:click=decrement disabled=op::updating!(model.count)>
            "-"
        </button>

        <p>
            {read!(model.count)}
            <Show when=op::updating!(model.count)>
                <span class="spinner">"⟳"</span>
            </Show>
        </p>
        <Show when=read!(model.date.is_some())>
            <p>"Last changed: " {read!(model.date.unwrap_or_default())}</p>
        </Show>

        <button on:click=increment disabled=move || model.count.pending().get()>
            "+"
        </button>
    }
}
```

The Leptos store is the primary API. `store(...)` returns a reactive model view and an action factory. `routine!` partitions an async routine at each `await`, so every synchronous segment is applied atomically:

```bash
rustup target add wasm32-unknown-unknown
cargo check --example cats
```

The cats model is a normal Rust struct. Clicking **Add Pip** calls `produce!` and adds the new item as a pending annotation; the button is disabled while that annotation is pending. **Settle annotation** commits it and re-enables the action. The cats example uses the lower-level compatibility API; new Leptos code should prefer `store(...)` and `routine!`.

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

store.draft();        // latest pending snapshot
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
store.model();                                    // reactive model view
store.draft();                                     // latest pending snapshot
store.pending();                                   // any pending annotation
store.produce(|model| { /* mutate the model */ });
store.produce_with(Op::Replace, |model| { /* mutate the model */ });
store.settle();                                    // resolve the latest annotation
```

The registry is an ordered `IndexMap<ProcessId, Annotation<T>>`. When a process annotates the same field again, its entry is removed and reinserted, so ordering reflects the latest annotation rather than process creation time.

## About

Liminal is a small Rust exploration of typed, reactive annotation state for optimistic UI and overlapping asynchronous work.

### Topics

`rust` `leptos` `state-management` `optimistic-updates` `reactive` `transactions`

### License

MIT

