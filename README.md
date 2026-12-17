<table align="center">
  <tr>
    <td valign="middle">
      <img src="media/liminal-state-layers.png" alt="Liminal hummingbird logo representing overlapping pending states" width="180">
    </td>
    <td valign="middle">
      <h1>Liminal</h1>
    </td>
  </tr>
</table>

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
use liminal::{store, Op, Store};
use liminal::view;
use liminal::op;

#[derive(Clone, PartialEq, Store)]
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

    let increment = action(view::routine! {
        op::updating!(model.count + 1);
        op::updating!(model.date = Some(now()));

        sleep(Duration::from_secs(10)).await;
        model.date = Some(now());
    });

    let decrement = action(view::routine! {
        op::updating!(model.count - 1);
        op::updating!(model.date = Some(now()));

        sleep(Duration::from_secs(10)).await;
        model.date = Some(now());
    });

    let date = view::read!(model.date);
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
            {view::read!(model.count)}
            {view::is!(op::updating!(model.count), <span class="spinner">"⟳"</span>)}
        </p>

        {view::is!(model.date.is_some(), <p>"Date: " {view::read!(model.date.map(|date| HumanTime::from(DateTime::parse_from_rfc3339(&date).unwrap()).to_string()).unwrap_or_default())}</p>)}

        <button on:click=increment disabled=op::updating!(model.count)>
            "+"
        </button>
    }
}
```

The Leptos store is the primary API. `store(...)` returns a reactive model view and an action factory. `routine!` partitions an async routine at each `await`, so every synchronous segment is applied atomically:

```bash
rustup target add wasm32-unknown-unknown
cargo check --manifest-path demo/Cargo.toml --target wasm32-unknown-unknown
npx playwright test
```

### Item operation markers

Use `#[liminal::item]` for values that need optimistic item-level state. The macro adds a hidden operation set to the generated type; callers continue to work with the declared fields as ordinary Rust values:

```rust
#[liminal::item]
#[derive(Clone, PartialEq)]
struct Cat {
    id: String,
    name: String,
}

model.cats.insert(op::set::adding!(Cat {
    id: view::id!(),
    name: "—".into(),
}));
```

Read markers with `op::is` and set them with `op::set`:

```rust
let pending = op::is::pending!(cat);
let removing = op::is::removing!(cat);
let cat = op::set::removing!(cat);
```

Markers can be combined without changing the item's business fields. They are intended for optimistic placeholders, disabled controls, and transition labels while the underlying action is in flight.

The cattery demo uses this API for optimistic placeholders and adoption transitions. Run it with `trunk serve` from `demo/`, or run the Playwright suite from the repository root for the browser regression coverage.

`produce!` always creates its draft when it is called. Do not read a value before an `await` and assign that snapshot later; mutate the current draft instead:

```rust
sleep(Duration::from_secs(10)).await;
liminal::produce!(store, |model| model.name.push('!'));
```

That block observes every update that settled during the sleep. The macro cannot make an arbitrary captured value fresh, so assigning a pre-read `name` is intentionally not the safe form.

```rust
let store = liminal::new(Model {
    cats: indexmap::IndexSet::new(),
});
store.produce(|model| {
    model.cats.insert(op::set::adding!(Cat::new(
        liminal::id!(),
        "Pip".into(),
        "cat.jpg".into(),
    )));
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

The demo uses `chrono-humanize` to format timestamps at the view boundary:

```rust
view::read!(model.date.map(|date| HumanTime::from(DateTime::parse_from_rfc3339(&date).unwrap()).to_string()).unwrap_or_default())
// "just now", "2 seconds ago", "3 minutes ago", ...
```

## About

Liminal is a small Rust exploration of typed, reactive annotation state for optimistic UI and overlapping asynchronous work.

### Topics

`rust` `leptos` `state-management` `optimistic-updates` `reactive` `transactions`

### License

MIT

