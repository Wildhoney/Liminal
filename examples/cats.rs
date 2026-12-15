use leptos::prelude::*;
use liminal::{store, Liminal, Op};

#[derive(Clone, Debug, PartialEq)]
struct Cat {
    name: &'static str,
}

#[derive(Clone, Debug, PartialEq, Liminal)]
struct Model {
    cats: Vec<Cat>,
}

#[component]
fn App() -> impl IntoView {
    let store = store(Model {
        cats: vec![Cat { name: "Miso" }, Cat { name: "Juniper" }],
    });
    let add_store = store.clone();
    let add_cat = move |_| {
        add_store.produce_with(Op::Add, |draft| {
            draft.cats.push(Cat { name: "Pip" });
        });
    };
    let settle_store = store.clone();
    let settle = move |_| {
        settle_store.settle();
    };
    let committed_store = store.clone();
    let draft_store = store.clone();
    let pending_store = store.clone();
    let add_button_store = store.clone();
    let settle_button_store = store.clone();

    view! {
        <main>
            <h1>"Liminal cats"</h1>
            <p>"Committed state stays stable while a pending annotation is visible through draft()."</p>
            <section>
                <p>"Committed cats: " {move || committed_store.model().cats.len()}</p>
                <p>"Draft cats: " {move || draft_store.draft().cats.len()}</p>
                <Show when=move || pending_store.model().cats.pending()>
                    <p class="pending-cat">"Pip · pending"</p>
                </Show>
                <button on:click=add_cat disabled=move || add_button_store.model().cats.pending()>
                    "Add Pip"
                </button>
                <button on:click=settle disabled=move || !settle_button_store.model().cats.pending()>
                    "Settle annotation"
                </button>
            </section>
        </main>
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    mount_to_body(App);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("Build this example for wasm32-unknown-unknown to run it in a browser.");
}
