use leptos::prelude::*;
use liminal::op;

use crate::cattery::model::Cat;

#[component]
pub fn CatRow(
    cat: Cat,
    on_adopt: Callback<String>,
    on_favourite: Callback<String>,
) -> impl IntoView {
    let id = cat.id.clone();
    let favourite_id = id.clone();
    let pending = op::pending!(cat);
    let adding = op::adding!(cat);
    let removing = op::removing!(cat);

    view! {
        <tr class="cat">
            <td>
                <div class="cat-image">
                    <img src=cat.image alt="Cat" />
                    <Show when=move || adding>
                        <span class="cat-spinner" role="status" aria-label="Loading">
                            <span class="ant-spin-dot ant-spin-dot-spin">
                                <i class="ant-spin-dot-item"></i>
                                <i class="ant-spin-dot-item"></i>
                                <i class="ant-spin-dot-item"></i>
                                <i class="ant-spin-dot-item"></i>
                            </span>
                        </span>
                    </Show>
                </div>
            </td>
            <td><strong>{cat.name}</strong></td>
            <td class="favourite">
                <input
                    type="checkbox"
                    aria-label="Favourite"
                    prop:checked=cat.preferences.favourite
                    disabled=pending
                    on:change=move |_| on_favourite.run(favourite_id.clone())
                />
            </td>
            <td>
                <button
                    disabled=pending
                    on:click=move |_| on_adopt.run(id.clone())
                >
                    <Show when=move || removing fallback=|| view! { "Adopt" }>
                            <span class="button-spinner ant-spin-dot ant-spin-dot-spin" role="status" aria-label="Adopting">
                            <i class="ant-spin-dot-item"></i>
                            <i class="ant-spin-dot-item"></i>
                            <i class="ant-spin-dot-item"></i>
                            <i class="ant-spin-dot-item"></i>
                        </span>
                        "Adopting…"
                    </Show>
                </button>
            </td>
        </tr>
    }
}
