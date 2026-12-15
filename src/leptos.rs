//! Small Leptos bindings for turning a [`Field`](crate::Field) into signals.

use crate::{Field, LiminalModel, ProcessId, State};
use ::leptos::prelude::*;
use std::sync::{Arc, RwLock};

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
    latest: Arc<RwLock<Option<ProcessId>>>,
    committed_signal: ReadSignal<T>,
    draft_signal: ReadSignal<T>,
    pending_signal: ReadSignal<bool>,
    refresh: Callback<()>,
}

impl<T> Store<T>
where
    T: Clone + Send + Sync + 'static,
{
    pub fn model(&self) -> T::View
    where
        T: LiminalModel,
    {
        T::view(&self.committed_signal.get(), &self.draft())
    }

    pub fn draft(&self) -> T {
        self.draft_signal.get()
    }

    pub fn pending(&self) -> bool {
        self.pending_signal.get()
    }

    pub fn committed_signal(&self) -> ReadSignal<T> {
        self.committed_signal
    }

    pub fn draft_signal(&self) -> ReadSignal<T> {
        self.draft_signal
    }

    pub fn pending_signal(&self) -> ReadSignal<bool> {
        self.pending_signal
    }

    pub fn produce<F>(&self, mutate: F) -> Transaction<T>
    where
        T: LiminalModel,
        F: FnOnce(&mut T::Draft),
    {
        self.produce_with(crate::Op::Update(()), mutate)
    }

    pub fn produce_with<F>(&self, op: crate::Op<()>, mutate: F) -> Transaction<T>
    where
        T: LiminalModel,
        F: FnOnce(&mut T::Draft),
    {
        let mut draft = self.draft().draft();
        mutate(&mut draft);
        let draft = T::finish(draft);
        let process = self.state.process();
        self.state.model.annotate_with(process, draft, op);
        *self.latest.write().unwrap() = Some(process);
        self.refresh();
        Transaction {
            store: self.clone(),
            process,
        }
    }

    fn commit_process(&self, process: ProcessId) -> Option<T> {
        let result = self.state.model.commit(process);
        if self.latest.read().unwrap().as_ref() == Some(&process) {
            *self.latest.write().unwrap() = None;
        }
        self.refresh();
        result
    }

    fn rollback_process(&self, process: ProcessId) -> bool {
        let result = self.state.model.rollback(process);
        if self.latest.read().unwrap().as_ref() == Some(&process) {
            *self.latest.write().unwrap() = None;
        }
        self.refresh();
        result
    }

    pub fn settle(&self) -> Option<T> {
        let process = self.latest.write().unwrap().take()?;
        let result = self.state.model.commit(process);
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
    pub fn commit(self) -> Option<T> {
        self.store.commit_process(self.process)
    }

    pub fn rollback(self) -> bool {
        self.store.rollback_process(self.process)
    }
}

/// Create a signal-backed store inside a Leptos component or hook.
pub fn store<T>(initial: T) -> Store<T>
where
    T: LiminalModel,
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
        latest: Arc::new(RwLock::new(None)),
        committed_signal: committed,
        draft_signal: draft,
        pending_signal: pending,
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
