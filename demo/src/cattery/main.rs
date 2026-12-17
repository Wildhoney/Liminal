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

    view! {
        <main>
            <Header logo=placeholders.logo on_add=actions.add on_new=actions.new />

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
                        {view::is!(model.cats.is_empty(), <Empty />)}
                        {view::read!(model.cats.into_iter().map(|cat| {
                            view! { <CatRow cat on_adopt=actions.adopt /> }
                        }).collect_view())}
                    </tbody>
                </table>
            </section>
        </main>
    }
}
