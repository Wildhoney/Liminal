use leptos::prelude::*;
use liminal::leptos::use_store;
use liminal::Op;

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
    let transaction = store.transaction();
    let add_transaction = transaction.clone();

    let add_cat = move |_| {
        add_transaction.clone().annotate_with(
            Model {
                cats: vec![
                    Cat { name: "Miso" },
                    Cat { name: "Juniper" },
                    Cat { name: "Pip" },
                ],
            },
            Op::Add,
        );
    };
    let settle = move |_| {
        transaction.clone().commit();
    };

    view! {
        <main>
            <h1>"Liminal cats"</h1>
            <p>"Committed state stays stable while a pending annotation is visible through draft()."</p>
            <section>
                <p>"Committed cats: " {move || store.committed.get().cats.len()}</p>
                <p>"Draft cats: " {move || store.draft.get().cats.len()}</p>
                <Show when=move || store.pending.get()>
                    <p class="pending-cat">"Pip · pending"</p>
                </Show>
                <button on:click=add_cat>"Annotate a cat"</button>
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
