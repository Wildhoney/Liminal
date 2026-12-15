use leptos::prelude::*;
use liminal::{Op, State};

#[derive(Clone, Debug, PartialEq)]
struct Cats {
    names: Vec<&'static str>,
}

#[component]
fn App() -> impl IntoView {
    let state = State::new(Cats {
        names: vec!["Miso", "Juniper"],
    });
    let process = state.process();
    let field = state.model.clone();
    let count = RwSignal::new(0_u8);
    let draft_count = RwSignal::new(field.draft().names.len());
    let add_field = field.clone();
    let settle_field = field.clone();

    let add_cat = move |_| {
        let next = count.get() + 1;
        count.set(next);
        add_field.annotate(
            process,
            Op::Add,
            Cats {
                names: vec!["Miso", "Juniper", "Pip"],
            },
        );
        draft_count.set(add_field.draft().names.len());
    };
    let settle = move |_| {
        settle_field.commit(process);
        draft_count.set(settle_field.draft().names.len());
    };

    view! {
        <main>
            <h1>"Liminal cats"</h1>
            <p>"Committed state stays stable while a pending annotation is visible through draft()."</p>
            <section>
                <p>"Committed cats: " {move || field.get().names.len()}</p>
                <p>"Draft cats: " {move || draft_count.get()}</p>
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
