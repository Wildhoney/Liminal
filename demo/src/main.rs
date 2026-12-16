use gloo_timers::future::sleep;
use leptos::prelude::*;
use liminal::{read, routine, store, Liminal, Op};
use liminal::op;
use std::time::Duration;

#[derive(Clone, PartialEq, Liminal)]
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

    let mut increment = action(routine! {
        model.count += Op::Update(1);
        model.date = Some(now());
        sleep(Duration::from_secs(2)).await;
        model.count += 1;
        model.date = Some(now());
    });

    let mut decrement = action(routine! {
        model.count -= Op::Update(1);
        model.date = Some(now());
        sleep(Duration::from_secs(2)).await;
        model.count -= 1;
        model.date = Some(now());
    });

    let date = read!(model.date);
    Effect::new(move |_| {
        if let Some(date) = date() {
            web_sys::console::log_1(&format!("Liminal date changed: {date}").into());
        }
    });

    let run_increment = move |_| {
        leptos::task::spawn_local(increment(()));
    };
    let run_decrement = move |_| {
        leptos::task::spawn_local(decrement(()));
    };

    view! {
        <main>
            <div>
                <p class="pending">"LIMINAL / TRANSACTIONAL INTENT"</p>
                <h1>"Liminal"</h1>
                <small>"One reality. Many intentions."</small>
                <p class="lede">"Reactive state for overlapping optimistic updates, with one atomic refresh per synchronous action segment."</p>
            </div>
            <section class="card">
                <p class="value">
                    {read!(model.count)}
                    <Show when=op::updating!(model.count)>
                        <span class="spinner" aria-label="pending"></span>
                    </Show>
                </p>
                <p class="meta">
                    <Show when=read!(model.date.is_some())>
                        <span>"Last changed: " {read!(model.date.unwrap_or_default())}</span>
                    </Show>
                    <span>{move || if model.count.pending().get() { "pending" } else { "settled" }}</span>
                </p>
            </section>
            <div class="actions">
                <button on:click=run_decrement>"Decrease"</button>
                <button on:click=run_increment>"Increase"</button>
            </div>
        </main>
    }
}

fn main() {
    mount_to_body(App);
}
