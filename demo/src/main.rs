use gloo_timers::future::sleep;
use leptos::prelude::*;
use liminal::{Liminal, Op};
use std::time::Duration;

#[derive(Clone, PartialEq, Liminal)]
struct Model {
    count: i64,
    name: String,
    date: String,
}

#[component]
fn App() -> impl IntoView {
    let store = liminal::new(Model {
        count: 0,
        name: "Miso".into(),
        date: "never".into(),
    });

    let mut increment = store.action(liminal::action! {
        model.count += Op::Update(1);
        model.name.push('!');
        model.date.clear();
        model.date.push_str("increment pending");
        sleep(Duration::from_secs(2)).await;
        model.count += 1;
        model.name.push('!');
        model.date.clear();
        model.date.push_str("incremented");
    });

    let mut decrement = store.action(liminal::action! {
        model.count -= Op::Update(1);
        model.date.clear();
        model.date.push_str("decrement pending");
        sleep(Duration::from_secs(2)).await;
        model.count -= 1;
        model.date.clear();
        model.date.push_str("decremented");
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
                <p class="value">{move || store.model().count.value}</p>
                <p>{move || store.model().name.value}</p>
                <p class="meta">
                    <span>{move || store.model().date.value}</span>
                    <span>{move || if store.model().count.pending() { "pending" } else { "settled" }}</span>
                </p>
            </section>
            <div class="actions">
                <button on:click=run_decrement disabled=move || store.model().count.pending()>"Decrease"</button>
                <button on:click=run_increment disabled=move || store.model().count.pending()>"Increase"</button>
            </div>
        </main>
    }
}

fn main() {
    mount_to_body(App);
}
