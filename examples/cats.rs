use leptos::prelude::*;
use liminal::{store, Liminal};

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
    let add_cat = move |_| {
        liminal::produce!(store, |model| {
            model.cats.push(Cat { name: "Pip" });
        });
    };
    let settle = move |_| {
        store.settle();
    };

    view! {
        <main>
            <h1>"Liminal cats"</h1>
            <p>"Committed state stays stable while a pending annotation is visible through draft()."</p>
            <section>
                <p>"Committed cats: " {move || store.model().cats.len()}</p>
                <p>"Draft cats: " {move || store.draft().cats.len()}</p>
                <Show when=move || store.model().cats.pending()>
                    <p class="pending-cat">"Pip · pending"</p>
                </Show>
                <button on:click=add_cat disabled=move || store.model().cats.pending()>
                    "Add Pip"
                </button>
                <button on:click=settle disabled=move || !store.model().cats.pending()>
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
