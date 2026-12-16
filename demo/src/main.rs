use gloo_timers::future::sleep;
use leptos::prelude::*;
use liminal::{routine, store, Liminal, Op};
use liminal::view;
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

    let increment = action(routine! {
        model.count += Op::Update(1);
        model.date = Some(now());

        sleep(Duration::from_secs(2)).await;

        model.count = 1;
        model.date = Some(now());
    });

    let decrement = action(routine! {
        model.count -= Op::Update(1);
        model.date = Some(now());

        sleep(Duration::from_secs(2)).await;

        model.count -= 1;
        model.date = Some(now());
    });

    let date = view::read!(model.date);
    Effect::new(move |_| {
        if let Some(date) = date() {
            web_sys::console::log_1(&format!("Liminal date changed: {date}").into());
        }
    });

    view! {
        <main>
            <div>
                <h1>"Liminal"</h1>
            </div>

            <section class="card">
                <p class="value">
                    {view::read!(model.count)}
                    {view::when!(op::updating!(model.count), <span class="spinner" aria-label="pending"></span>)}
                </p>

                <p class="meta">
                    <Show when=view::read!(model.date.is_some())>
                        <span>"Last changed: " {view::read!(model.date.unwrap_or_default())}</span>
                    </Show>

                    <span>{view::read!(if op::pending!(model.count) { "pending" } else { "settled" })}</span>
                </p>
            </section>

            <div class="actions">
                <button on:click=decrement>"Decrease"</button>
                <button on:click=increment>"Increase"</button>
            </div>
        </main>
    }
}

fn main() {
    mount_to_body(App);
}
