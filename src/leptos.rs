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
    pub fn transaction(&self) -> Transaction<T> {
        Transaction {
            store: self.clone(),
            process: self.state.process(),
        }
    }

    fn annotate_process(&self, process: ProcessId, value: T) {
        self.state.model.annotate(process, value);
        self.refresh();
    }

    fn annotate_process_with(&self, process: ProcessId, value: T, op: crate::Op) {
        self.state.model.annotate_with(process, value, op);
        self.refresh();
    }

    fn commit_process(&self, process: ProcessId) -> Option<T> {
        let result = self.state.model.commit(process);
        self.refresh();
        result
    }

    fn rollback_process(&self, process: ProcessId) -> bool {
        let result = self.state.model.rollback(process);
        self.refresh();
        result
    }

    pub fn refresh(&self) {
        self.refresh.run(());
    }
}

/// A process-scoped transaction. Its process identity is never handled by the view.
#[derive(Clone)]
pub struct Transaction<T> {
    store: Store<T>,
    process: ProcessId,
}

impl<T> Transaction<T>
where
    T: Clone + Send + Sync + 'static,
{
    pub fn annotate(self, value: T) -> Self {
        self.store.annotate_process(self.process, value);
        self
    }

    pub fn annotate_with(self, value: T, op: crate::Op) -> Self {
        self.store.annotate_process_with(self.process, value, op);
        self
    }

    pub fn commit(self) -> Option<T> {
        self.store.commit_process(self.process)
    }

    pub fn rollback(self) -> bool {
        self.store.rollback_process(self.process)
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
