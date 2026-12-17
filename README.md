<p align="center">
  <img src="media/liminal-state-layers.png" alt="Liminal hummingbird logo" width="360">
</p>

<p align="center"><small>Reactive Rust state for overlapping optimistic updates.</small></p>

## Getting started

```toml
[dependencies]
liminal = "0.1"
leptos = { version = "0.7", features = ["csr"] }
js-sys = "0.3"
```

```rust
use gloo_timers::future::sleep;
use leptos::prelude::*;
use liminal::{op, store, view, Op, Store};
use std::time::Duration;

#[derive(Clone, PartialEq, Store)]
struct Model {
    count: i64,
    date: Option<String>,
}

fn now() -> String {
    js_sys::Date::new_0().to_iso_string().into()
}

#[component]
fn App() -> impl IntoView {
    let (model, mut action) = store(Model {
        count: 0,
        date: None,
    });

    let increment = action(view::routine! {
        model.count += Op::Update(1);
        model.date = Some(now());

        sleep(Duration::from_secs(10)).await;

        model.count += 1;
        model.date = Some(now());
    });

    let decrement = action(view::routine! {
        model.count -= Op::Update(1);
        model.date = Some(now());

        sleep(Duration::from_secs(10)).await;

        model.count -= 1;
        model.date = Some(now());
    });

    Effect::new(move |_| {
        if let Some(date) = view::read!(model.date)() {
            web_sys::console::log_1(&format!("Liminal date changed: {date}").into());
        }
    });

    view! {
        <button on:click=decrement disabled=op::updating!(model.count)>
            "-"
        </button>

        <p>
            {view::read!(model.count)}
            {view::is!(op::updating!(model.count), <span>" pending"</span>)}
        </p>

        {view::is!(model.date.is_some(), <p>"Date: " {view::read!(model.date.unwrap_or_default())}</p>)}

        <button on:click=increment disabled=op::updating!(model.count)>
            "+"
        </button>
    }
}
```

`store` returns the reactive model view and an action factory. `routine!` receives the current model for each segment, so updates after an `await` do not reuse a stale snapshot. `Op::Update(value)` is optimistic; a normal assignment or update changes the committed model.

## Item operations

Use `#[liminal::entity]` for collection entities that need optimistic operation markers:

```rust
#[liminal::entity]
#[derive(Clone, PartialEq)]
struct Cat {
    id: String,
    name: String,
}

model.cats.insert(op::add!(Cat {
    id: liminal::id!(),
    name: "—".into(),
}));
```

The flattened operation macros distinguish setting a marker from reading it:

```rust
op::add!(cat);    // mark an item as being added
op::adding!(cat); // check the adding marker

op::remove!(cat);
op::removing!(cat);

op::update!(value);
op::updating!(value);
```

Markers are useful for optimistic placeholders, disabled controls, and transition labels. The older `op::set::*` and `op::is::*` namespaces remain available for compatibility.

## Semantics

Pending annotations are ordered by their latest write. `.draft()` returns the newest pending value and falls back to the committed value when no annotations remain. Resolving the newest annotation reveals the previous pending value rather than discarding it.

For a lower-level store, use `liminal::new`:

```rust
let store = liminal::new(Model {
    count: 0,
    date: None,
});

store.produce(|model| {
    model.count += 1;
});

store.draft();
store.settle();
```

## Development

```bash
rustup target add wasm32-unknown-unknown
cargo test --workspace
cargo check --manifest-path demo/Cargo.toml --target wasm32-unknown-unknown
```

The Leptos demo lives in `demo/` and uses the Cattery example to demonstrate optimistic additions, API resolution, and removal transitions.

The Cattery name column has an icon-only sort control that toggles ascending and descending order while preserving the table layout.

## License

MIT
