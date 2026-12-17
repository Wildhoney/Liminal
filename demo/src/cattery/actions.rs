use gloo_timers::future::sleep;
use liminal::op;
use liminal::view;
use liminal::{ActionBody, ActionRunner, SharedActionRunner};
use std::time::Duration;

use crate::cattery::data::get_cat;
use crate::cattery::model::{Cat, Model, Placeholders};

pub struct Actions {
    pub add: SharedActionRunner,
    pub adopt: SharedActionRunner,
    pub new: SharedActionRunner,
}

pub fn create(
    mut action: impl FnMut(ActionBody<Model>) -> ActionRunner,
    placeholders: Placeholders,
) -> Actions {
    let add = action(view::routine! {
        let id = view::id!();

        op::list::add!(model.cats, op::set::adding! Cat {
            id: id.clone(),
            name: "—".into(),
            image: placeholders.empty.into(),
        });

        let result = get_cat(id.clone()).await;
        op::list::update!(model.cats, result, |a| a.id == id);
    });

    let adopt = action(view::routine! { |id| {
        op::list::remove!(model.cats, op::set::removing! cat, |existing| existing.id == id);

        sleep(Duration::from_millis(500 + (js_sys::Math::random() * 2_000.0) as u64)).await;
        op::list::remove!(model.cats, cat, |a| a.id == id);
    } });

    let new = action(view::routine! {
        model.cats = Vec::new();
        sleep(Duration::from_secs(2)).await;
        model.cats = Vec::new();
    });

    Actions {
        add: view::shared!(add),
        adopt: view::shared!(adopt),
        new: view::shared!(new),
    }
}
