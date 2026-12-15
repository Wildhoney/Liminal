//! Small Leptos bindings for turning a [`Field`](crate::Field) into signals.

use crate::{Field, ProcessId, State};
use ::leptos::prelude::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct FieldSignals<T> {
    pub committed: ReadSignal<T>,
    pub draft: ReadSignal<T>,
    pub pending: ReadSignal<bool>,
    pub refresh: Callback<()>,
}

/// A Leptos-owned Liminal store with exported reactive views.
#[derive(Clone)]
pub struct Store<T> {
    state: Arc<State<T>>,
    pub committed: ReadSignal<T>,
    pub draft: ReadSignal<T>,
    pub pending: ReadSignal<bool>,
    refresh: Callback<()>,
}

impl<T> Store<T>
where
    T: Clone + Send + Sync + 'static,
{
    pub fn field(&self) -> Arc<Field<T>> {
        self.state.model.clone()
    }

    pub fn process(&self) -> ProcessId {
        self.state.process()
    }

    pub fn refresh(&self) {
        self.refresh.run(());
    }
}

/// Create a signal-backed store inside a Leptos component or hook.
pub fn use_store<T>(initial: T) -> Store<T>
where
    T: Clone + Send + Sync + 'static,
{
    let state = Arc::new(State::new(initial));
    let field = state.model.clone();
    let (committed, set_committed) = signal(field.get());
    let (draft, set_draft) = signal(field.draft());
    let (pending, set_pending) = signal(field.pending());
    let refresh = Callback::new(move |_| {
        set_committed.set(field.get());
        set_draft.set(field.draft());
        set_pending.set(field.pending());
    });

    Store {
        state,
        committed,
        draft,
        pending,
        refresh,
    }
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
