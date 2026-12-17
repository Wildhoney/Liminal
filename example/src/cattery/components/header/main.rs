use leptos::prelude::*;

#[component]
pub fn Header(
    logo: &'static str,
    favourited: Signal<usize>,
    render_count: Signal<usize>,
    on_add: Callback<()>,
    on_new: Callback<()>,
) -> impl IntoView {
    view! {
        <header class="hero">
            <div class="hero-row">
                <div class="brand">
                    <img class="logo" src=logo alt="Cattery cat logo" />
                    <h1>"Cattery"</h1>
                </div>

                <div class="actions">
                    <span class="favourited-count">
                        {move || format!("Favourited: {}", favourited.get())}
                        <span class="metadata-separator" aria-hidden="true">" · "</span>
                        {move || format!("Renders: {}", render_count.get())}
                    </span>
                    <button on:click=move |_| on_add.run(())>
                        <span class="button-icon" aria-hidden="true">"＋"</span>
                        "Add cat"
                    </button>
                    <button on:click=move |_| on_new.run(())>
                        <span class="button-icon" aria-hidden="true">"↻"</span>
                        "New cattery"
                    </button>
                </div>
            </div>
        </header>
    }
}
