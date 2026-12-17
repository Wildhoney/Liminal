mod actions;
mod data;
mod model;

mod components;

use components::{cat::CatRow, empty::EmptyState, header::Header};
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
    let actions = create(action, placeholders);

    let add = actions.add.clone();
    let on_add = Callback::new(move |_| {
        ((**add).borrow_mut())(String::new());
    });

    let new = actions.new.clone();
    let on_new = Callback::new(move |_| {
        ((**new).borrow_mut())(String::new());
    });

    let adopt = actions.adopt.clone();
    let on_adopt = Callback::new(move |id: String| {
        ((**adopt).borrow_mut())(id);
    });

    view! {
        <main>
            <Header logo=placeholders.logo on_add on_new />

            <section class="cats">
                <table>
                    <colgroup>
                        <col class="cat-column" />
                        <col />
                        <col class="action-column" />
                    </colgroup>

                    <thead>
                        <tr>
                            <th>"Cat"</th>
                            <th>"Name"</th>
                            <th>"Action"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {view::is!(model.cats.is_empty(), <EmptyState />)}
                        {view::read!(model.cats.into_iter().map(|cat| {
                            view! { <CatRow cat on_adopt=on_adopt /> }
                        }).collect_view())}
                    </tbody>
                </table>
            </section>
        </main>
    }
}
