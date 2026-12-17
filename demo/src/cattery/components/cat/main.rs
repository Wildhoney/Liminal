use leptos::prelude::*;
use liminal::op;

use crate::cattery::model::Cat;

#[component]
pub fn CatRow(cat: Cat, on_adopt: Callback<String>) -> impl IntoView {
    let id = cat.id.clone();
    let pending = op::is::pending!(cat);
    let removing = op::is::removing!(cat);

    view! {
        <tr class="cat">
            <td><img src=cat.image alt="Cat" /></td>
            <td><strong>{cat.name}</strong></td>
            <td>
                <button
                    disabled=pending
                    on:click=move |_| on_adopt.run(id.clone())
                >
                    {if removing { "Adopting..." } else { "Adopted" }}
                </button>
            </td>
        </tr>
    }
}
