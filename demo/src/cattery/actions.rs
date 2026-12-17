use gloo_timers::future::sleep;
use leptos::prelude::Callback;
use liminal::op;
use liminal::view;
use liminal::{ActionFactory, LiminalItem};
use std::time::Duration;

use crate::cattery::data::get_cat as fetch_cat;
use crate::cattery::model::{Cat, Model};

pub struct Actions {
    pub add: Callback<()>,
    pub adopt: Callback<String>,
    pub new: Callback<()>,
}

pub fn create(mut action: ActionFactory<Model>) -> Actions {
    let add = view::action!(view::shared!(action(view::routine! {
        let id = view::id!();

        model.cats.insert(op::add!(Cat::empty(id.clone())));

        let result = fetch_cat(id.clone()).await;
        if let Ok(cat) = result {
            model.cats.update(cat, |a| a.id == id);
        } else {
            if let Some(cat) = view::read!(model.cats)
                .iter()
                .find(|cat| cat.id == id)
                .cloned()
            {
                model.cats.remove(cat);
            }
        }
    })));

    let adopt = view::action!(
        view::shared!(action(view::routine! { |id| {
            if let Some(cat) = view::read!(model.cats)
                .iter()
                .find(|cat| cat.id == id)
                .cloned()
            {
                model.cats.remove(op::remove!(cat));
            }

            sleep(Duration::from_millis(500 + (js_sys::Math::random() * 2_000.0) as u64)).await;
            if let Some(cat) = view::read!(model.cats)
                .iter()
                .find(|cat| cat.id == id)
                .cloned()
            {
                model.cats.remove(cat.without_operations());
            }
        } })),
        String
    );

    let new = view::action!(view::shared!(action(view::routine! {
        model.cats = indexmap::IndexSet::new();
    })));

    Actions { add, adopt, new }
}
