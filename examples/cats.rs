use leptos::prelude::*;
use liminal::leptos::use_field;
use liminal::{pending, Op, State};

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
    let signals = use_field(field.clone());
    let add_field = field.clone();
    let settle_field = field.clone();
    let add_refresh = signals.refresh.clone();
    let settle_refresh = signals.refresh.clone();

    let add_cat = move |_| {
        add_field.annotate_pending(
            process,
            Op::Add,
            pending!(Cats {
                names: vec!["Miso", "Juniper", "Pip"],
            }),
        );
        add_refresh.run(());
    };
    let settle = move |_| {
        settle_field.commit(process);
        settle_refresh.run(());
    };

    view! {
        <main>
            <h1>"Liminal cats"</h1>
            <p>"Committed state stays stable while a pending annotation is visible through draft()."</p>
            <section>
                <p>"Committed cats: " {move || signals.committed.get().names.len()}</p>
                <p>"Draft cats: " {move || signals.draft.get().names.len()}</p>
                <Show when=move || signals.pending.get()>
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
