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
    let process = store.process();
    let field = store.field();
    let add_field = field.clone();
    let settle_field = field.clone();
    let add_store = store.clone();
    let settle_store = store.clone();

    let add_cat = move |_| {
        add_field.annotate_with(
            process,
            Model {
                cats: vec![
                    Cat { name: "Miso" },
                    Cat { name: "Juniper" },
                    Cat { name: "Pip" },
                ],
            },
            Op::Add,
        );
        add_store.refresh();
    };
    let settle = move |_| {
        settle_field.commit(process);
        settle_store.refresh();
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
