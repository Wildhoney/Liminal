//! Small Leptos bindings for turning a [`Field`](crate::Field) into signals.

use crate::{Field, LiminalModel, ProcessId, State};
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
pub struct Store<T> {
    state: RwSignal<Arc<State<T>>>,
    latest: RwSignal<Option<ProcessId>>,
    committed_signal: RwSignal<T>,
    draft_signal: RwSignal<T>,
    pending_signal: RwSignal<bool>,
}

impl<T> Copy for Store<T> {}

impl<T> Clone for Store<T> {
    fn clone(&self) -> Self {
        *self
    }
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

    /// Attach an async callback to this store without requiring a cloned handle.
    pub fn action<A, F, Fut>(&self, action: F) -> impl FnMut(A) -> Fut
    where
        F: FnMut(Store<T>, A) -> Fut,
    {
        let mut action = action;
        let store = *self;
        move |argument| action(store, argument)
    }

    pub fn committed_signal(&self) -> RwSignal<T> {
        self.committed_signal
    }

    pub fn draft_signal(&self) -> RwSignal<T> {
        self.draft_signal
    }

    pub fn pending_signal(&self) -> RwSignal<bool> {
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
        let process = self.state.get().process();
        self.state.get().model.annotate_with(process, draft, op);
        self.latest.set(Some(process));
        self.refresh();
        Transaction {
            store: self.clone(),
            process,
        }
    }

    fn commit_process(&self, process: ProcessId) -> Option<T> {
        let result = self.state.get().model.commit(process);
        if self.latest.get() == Some(process) {
            self.latest.set(None);
        }
        self.refresh();
        result
    }

    fn rollback_process(&self, process: ProcessId) -> bool {
        let result = self.state.get().model.rollback(process);
        if self.latest.get() == Some(process) {
            self.latest.set(None);
        }
        self.refresh();
        result
    }

    pub fn settle(&self) -> Option<T> {
        let process = self.latest.get()?;
        self.latest.set(None);
        let result = self.state.get().model.commit(process);
        self.refresh();
        result
    }

    pub fn refresh(&self) {
        let field = self.state.get().model.clone();
        self.committed_signal.set(field.get());
        self.draft_signal.set(field.draft());
        self.pending_signal.set(field.pending());
    }
}

/// A process-scoped transaction. Its process identity is never handled by the view.
#[derive(Clone, Copy)]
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
    Store {
        state: RwSignal::new(state),
        latest: RwSignal::new(None),
        committed_signal: RwSignal::new(field.get()),
        draft_signal: RwSignal::new(field.draft()),
        pending_signal: RwSignal::new(field.pending()),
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
