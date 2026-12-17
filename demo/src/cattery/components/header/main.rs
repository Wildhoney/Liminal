use leptos::prelude::*;

#[component]
pub fn Header(logo: &'static str, on_add: Callback<()>, on_new: Callback<()>) -> impl IntoView {
    view! {
        <header class="hero">
            <div class="hero-row">
                <div class="brand">
                    <img class="logo" src=logo alt="Cattery cat logo" />
                    <h1>"Cattery"</h1>
                </div>

                <div class="actions">
                    <button on:click=move |_| on_add.run(())>"Add cat"</button>
                    <button on:click=move |_| on_new.run(())>"New cattery"</button>
                </div>
            </div>
        </header>
    }
}
