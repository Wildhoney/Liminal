//! Small Leptos bindings for turning a [`Field`](crate::Field) into signals.

use crate::Field;
use ::leptos::prelude::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct FieldSignals<T> {
    pub committed: ReadSignal<T>,
    pub draft: ReadSignal<T>,
    pub pending: ReadSignal<bool>,
    pub refresh: Callback<()>,
}

pub fn use_field<T>(field: Arc<Field<T>>) -> FieldSignals<T>
where
    T: Clone + Send + Sync + 'static,
{
    let (committed, set_committed) = signal(field.get());
    let (draft, set_draft) = signal(field.draft());
    let (pending, set_pending) = signal(field.pending());
    let refresh = Callback::new(move |_| {
        set_committed.set(field.get());
        set_draft.set(field.draft());
        set_pending.set(field.pending());
    });

    FieldSignals {
        committed,
        draft,
        pending,
        refresh,
    }
}
