mod actions;
mod data;
mod model;

mod components;

use components::{cat::CatRow, empty::Empty, header::Header};
use leptos::prelude::*;
use liminal::store;
use liminal::view;

use self::actions::create;
use self::model::{Model, Placeholders};

#[component]
pub fn App() -> impl IntoView {
    let placeholders = Placeholders::new();
    let (model, action) = store(Model {
        cats: indexmap::IndexSet::new(),
    });
    let actions = create(action);
    let favourited = Signal::derive(view::read!(model
        .cats
        .iter()
        .filter(|cat| cat.preferences.favourite)
        .count()));
    let (render_count, set_render_count) = signal(0_usize);
    Effect::new(move |_| {
        let _ = view::read!(model.cats)();
        set_render_count.update(|count| *count += 1);
    });
    let (ascending, set_ascending) = signal(true);
    let sort_name = move |_| {
        let next = ascending.get_untracked();
        actions.sort_name.run(next);
        set_ascending.set(!next);
    };

    view! {
        <main>
            <Header
                logo=placeholders.logo
                favourited
                render_count=render_count.into()
                on_add=actions.add
                on_new=actions.new
            />

            <section class="cats">
                <table>
                    <colgroup>
                        <col class="cat-column" />
                        <col />
                        <col class="favourite-column" />
                        <col class="action-column" />
                    </colgroup>

                    <thead>
                        <tr>
                            <th>"Cat"</th>
                            <th>
                                "Name "
                                <button
                                    class="sort-button"
                                    aria-label="Sort by name"
                                    on:click=sort_name
                                >
                                    {move || if ascending.get() { "↑" } else { "↓" }}
                                </button>
                            </th>
                            <th>"Favourite"</th>
                            <th></th>
                        </tr>
                    </thead>
                    <tbody>
                        {view::is!(view::read!(model.cats)().is_empty(), <Empty />)}
                        {view::read!(model.cats.into_iter().map(|cat| {
                            view! {
                                <CatRow
                                    cat
                                    on_adopt=actions.adopt
                                    on_favourite=actions.favourite
                                />
                            }
                        }).collect_view())}
                    </tbody>
                </table>
            </section>
        </main>
    }
}
