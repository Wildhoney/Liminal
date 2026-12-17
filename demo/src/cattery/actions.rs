use gloo_timers::future::sleep;
use leptos::prelude::Callback;
use liminal::op;
use liminal::view;
use liminal::ActionFactory;
use std::time::Duration;

use crate::cattery::data::get_cat as fetch_cat;
use crate::cattery::model::{Cat, Model};

pub struct Actions {
    pub add: Callback<()>,
    pub adopt: Callback<String>,
    pub favourite: Callback<String>,
    pub new: Callback<()>,
    pub sort_name: Callback<bool>,
}

pub fn create(mut action: ActionFactory<Model>) -> Actions {
    let add = view::action!(view::shared!(action(view::routine! {
        let id = view::id!();

        model.cats.insert(op::add!(Cat::empty(id.clone())));

        let result = fetch_cat(id.clone()).await;
        sleep(Duration::from_secs(10)).await;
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

        sleep(Duration::from_secs(10)).await;
            model
                .cats
                .retain(|cat| {
                    let cat = cat.clone();
                    cat.id != id && !op::removing!(cat)
                });
        } })),
        String
    );

    let favourite = view::action!(
        view::shared!(action(view::routine! { |id| {
            if let Some(mut cat) = view::read!(model.cats)
                .iter()
                .find(|cat| cat.id == id)
                .cloned()
            {
                cat.preferences.favourite = !cat.preferences.favourite;
                model.cats.update(cat, |existing| existing.id == id);
            }
        } })),
        String
    );

    let new = view::action!(view::shared!(action(view::routine! {
        model.cats = indexmap::IndexSet::new();
    })));

    let sort_name = view::action!(
        view::shared!(action(view::routine! { |ascending| {
            let ascending = ascending == "true";
            let mut cats = view::read!(model.cats).into_iter().collect::<Vec<_>>();
            cats.sort_by(|left, right| {
                let ordering = left.name.to_lowercase().cmp(&right.name.to_lowercase());
                if ascending { ordering } else { ordering.reverse() }
            });
            model.cats = cats.into_iter().collect::<indexmap::IndexSet<_>>();
        } })),
        bool
    );

    Actions {
        add,
        adopt,
        favourite,
        new,
        sort_name,
    }
}
