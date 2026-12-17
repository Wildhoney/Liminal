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
        let mut cats = view::read!(model.cats).to_vec();
        let id = view::id!();
        cats.push(op::set::adding!(Cat {
            id: id.clone(),
            name: "—".into(),
            image: placeholders.placeholder.into(),
        }));
        model.cats = cats;

        let result = get_cat(id.clone()).await;
        let mut cats = view::read!(model.cats).to_vec();
        if let Ok(cat) = result {
            if let Some(existing) = cats.iter_mut().find(|existing| existing.id == id) {
                *existing = cat;
            }
        }
        model.cats = cats;
    });

    let adopt = action(view::routine! { |id| {
        let cats = view::read!(model.cats)
            .to_vec()
            .into_iter()
            .map(|cat| if cat.id == id { op::set::removing!(cat) } else { cat })
            .collect::<Vec<Cat>>();
        model.cats = cats;

        sleep(Duration::from_millis(500 + (js_sys::Math::random() * 2_000.0) as u64)).await;
        model.cats = view::read!(model.cats)
            .to_vec()
            .into_iter()
            .filter(|cat| cat.id != id)
            .collect::<Vec<Cat>>();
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
