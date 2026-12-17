use leptos::prelude::*;

#[component]
pub fn Empty() -> impl IntoView {
    view! {
        <tr>
            <td class="empty" colspan="3">"No cats yet – adopt your first one."</td>
        </tr>
    }
}
