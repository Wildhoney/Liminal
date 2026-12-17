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

        model.cats.insert(op::set::adding!(Cat {
            id: id.clone(),
            name: "—".into(),
            image: placeholders.empty.into(),
        }));

        let result = get_cat(id.clone()).await;
        if let Ok(cat) = result {
            model.cats.update(cat, |a| a.id == id);
        } else {
            model.cats.remove_where(|a| a.id == id);
        }
    });

    let adopt = action(view::routine! { |id| {
        model
            .cats
            .mark_where(liminal::Op::Removing, |existing| existing.id == id);

        sleep(Duration::from_millis(500 + (js_sys::Math::random() * 2_000.0) as u64)).await;
        model.cats.remove_where(|a| a.id == id);
    } });

    let new = action(view::routine! {
        model.cats = indexmap::IndexSet::new();
        sleep(Duration::from_secs(2)).await;
        model.cats = indexmap::IndexSet::new();
    });

    Actions {
        add: view::shared!(add),
        adopt: view::shared!(adopt),
        new: view::shared!(new),
    }
}
