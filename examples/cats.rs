use leptos::prelude::*;
use liminal::{use_store, Op};

#[derive(Clone, Debug, PartialEq)]
struct Cat {
    name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct Model {
    cats: Vec<Cat>,
}

#[component]
fn App() -> impl IntoView {
    let store = use_store(Model {
        cats: vec![Cat { name: "Miso" }, Cat { name: "Juniper" }],
    });
    let transaction = store.produce_with(Op::Add, |draft| {
        draft.cats.push(Cat { name: "Pip" });
    });
    let settle = move |_| {
        transaction.clone().commit();
    };
    let committed_store = store.clone();
    let draft_store = store.clone();
    let pending_store = store.clone();

    view! {
        <main>
            <h1>"Liminal cats"</h1>
            <p>"Committed state stays stable while a pending annotation is visible through draft()."</p>
            <section>
                <p>"Committed cats: " {move || committed_store.committed().cats.len()}</p>
                <p>"Draft cats: " {move || draft_store.draft().cats.len()}</p>
                <Show when=move || pending_store.pending()>
                    <p class="pending-cat">"Pip · pending"</p>
                </Show>
                <button on:click=settle>"Settle annotation"</button>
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
