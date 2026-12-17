//! Small Leptos bindings for turning a [`Field`](crate::Field) into signals.

use crate::{Field, LiminalModel, ProcessId, State};
use ::leptos::prelude::*;
use std::sync::Arc;
use std::{cell::RefCell, rc::Rc};
use std::{future::Future, pin::Pin};

/// The future returned by a Liminal action.
pub type ActionFuture = Pin<Box<dyn Future<Output = ()> + 'static>>;
/// The closure body supplied to a store action.
pub type ActionBody<T> = Box<dyn FnMut(Store<T>, String) -> ActionFuture>;
/// A callable action runner receiving its string argument.
pub type ActionRunner = Box<dyn FnMut(String)>;
/// A factory that turns an action body into a runner.
pub type ActionFactory<T> = Box<dyn FnMut(ActionBody<T>) -> ActionRunner>;
/// A runner that can be shared by Leptos callbacks and spawned tasks.
pub type SharedActionRunner = Arc<send_wrapper::SendWrapper<Rc<RefCell<ActionRunner>>>>;

#[derive(Clone)]
pub struct FieldSignals<T> {
    /// The committed value signal.
    pub committed: ReadSignal<T>,
    /// The latest pending value signal.
    pub draft: ReadSignal<T>,
    /// Whether any annotation is pending.
    pub pending: ReadSignal<bool>,
    /// Refreshes all three signals from the underlying field.
    pub refresh: Callback<()>,
}

/// A Leptos-owned Liminal store with exported reactive views.
pub struct Store<T: LiminalModel> {
    state: RwSignal<Arc<State<T>>>,
    latest: RwSignal<Option<ProcessId>>,
    committed_signal: RwSignal<T>,
    draft_signal: RwSignal<T>,
    pending_signal: RwSignal<bool>,
    view_signal: RwSignal<T::View>,
    #[cfg(test)]
    refresh_count: RwSignal<usize>,
}

impl<T: LiminalModel> Copy for Store<T> {}

impl<T: LiminalModel> Clone for Store<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Store<T>
where
    T: LiminalModel,
{
    /// Returns the reactive model view used by `view!`.
    pub fn model(&self) -> T::View {
        self.view_signal.get()
    }

    /// Returns the latest pending model snapshot.
    pub fn draft(&self) -> T {
        self.draft_signal.get()
    }

    /// Returns whether any model annotation is pending.
    pub fn pending(&self) -> bool {
        self.pending_signal.get()
    }

    #[cfg(test)]
    pub(crate) fn refresh_count(&self) -> usize {
        self.refresh_count.get()
    }

    /// Attach an async callback to this store without requiring a cloned handle.
    pub fn action(&self, action: ActionBody<T>) -> impl FnMut(String) -> ActionFuture {
        let mut action = action;
        let store = *self;
        move |argument| action(store, argument)
    }

    /// Returns the writable signal containing committed model state.
    pub fn committed_signal(&self) -> RwSignal<T> {
        self.committed_signal
    }

    /// Returns the writable signal containing the latest draft.
    pub fn draft_signal(&self) -> RwSignal<T> {
        self.draft_signal
    }

    /// Returns the writable signal indicating pending annotations.
    pub fn pending_signal(&self) -> RwSignal<bool> {
        self.pending_signal
    }

    /// Applies a synchronous mutation and refreshes reactive subscribers.
    pub fn produce<F>(&self, mutate: F) -> Transaction<T>
    where
        T: LiminalModel,
        F: FnOnce(&mut T::Draft),
    {
        self.produce_with_refresh(crate::Op::Update(()), mutate, true)
    }

    /// Allocates a process identity for overlapping work.
    pub fn process(&self) -> ProcessId {
        self.state.get().process()
    }

    /// Applies a mutation under an existing process identity.
    pub fn produce_for<F>(&self, process: ProcessId, mutate: F) -> Transaction<T>
    where
        F: FnOnce(&mut T::Draft),
    {
        self.produce_for_with_refresh(process, crate::Op::Update(()), mutate, true)
    }

    /// Applies a mutation with an explicit operation kind.
    pub fn produce_with<F>(&self, op: crate::Op<()>, mutate: F) -> Transaction<T>
    where
        T: LiminalModel,
        F: FnOnce(&mut T::Draft),
    {
        self.produce_with_refresh(op, mutate, true)
    }

    /// Records a transaction without notifying signal subscribers yet.
    ///
    /// This is used by `action!` for the final synchronous segment so its
    /// optimistic writes and settlement are observed as one reactive update.
    pub fn produce_without_refresh<F>(&self, mutate: F) -> Transaction<T>
    where
        T: LiminalModel,
        F: FnOnce(&mut T::Draft),
    {
        self.produce_with_refresh(crate::Op::Update(()), mutate, false)
    }

    /// Applies a process mutation without notifying subscribers immediately.
    pub fn produce_for_without_refresh<F>(&self, process: ProcessId, mutate: F) -> Transaction<T>
    where
        F: FnOnce(&mut T::Draft),
    {
        self.produce_for_with_refresh(process, crate::Op::Update(()), mutate, false)
    }

    fn produce_with_refresh<F>(&self, op: crate::Op<()>, mutate: F, refresh: bool) -> Transaction<T>
    where
        T: LiminalModel,
        F: FnOnce(&mut T::Draft),
    {
        let process = self.state.get().process();
        self.produce_for_with_refresh(process, op, mutate, refresh)
    }

    fn produce_for_with_refresh<F>(
        &self,
        process: ProcessId,
        op: crate::Op<()>,
        mutate: F,
        refresh: bool,
    ) -> Transaction<T>
    where
        F: FnOnce(&mut T::Draft),
    {
        let mut draft = self.draft().draft();
        mutate(&mut draft);
        let pending = T::has_pending(&draft);
        let draft = T::finish(draft);
        if pending {
            self.state.get().model.annotate_with(process, draft, op);
            self.latest.set(Some(process));
        } else {
            self.state.get().model.replace_for(process, draft);
            self.rebase_pending_snapshots();
        }
        if refresh || !pending {
            self.refresh();
        }
        Transaction {
            store: *self,
            process,
            pending,
        }
    }

    /// Commits an action's transactions and notifies subscribers once.
    /// Resolves a group of transactions and refreshes subscribers once.
    pub fn commit_transactions(&self, transactions: Vec<Transaction<T>>) {
        let had_transactions = !transactions.is_empty();
        let mut processes = Vec::new();
        for transaction in transactions {
            if !processes.contains(&transaction.process) {
                processes.push(transaction.process);
            }
        }

        // Resolve the final state of each process only after all synchronous
        // segments have run. A later segment may have settled the process with
        // `replace_for`, in which case committing an earlier optimistic
        // annotation would resurrect stale state.
        let mut committed = false;
        for process in processes {
            if self.state.get().model.draft_for(process).is_some() {
                committed |= self.state.get().model.commit(process).is_some();
                self.rebase_pending_snapshots();
            }
        }

        self.latest.set(None);
        if had_transactions && committed {
            self.refresh();
        }
    }

    fn commit_process(&self, process: ProcessId) -> Option<T> {
        let result = self.state.get().model.commit(process);
        self.rebase_pending_snapshots();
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

    /// Commits the latest pending process and refreshes the signals.
    pub fn settle(&self) -> Option<T> {
        let process = self.latest.get()?;
        self.latest.set(None);
        let result = self.state.get().model.commit(process);
        self.refresh();
        result
    }

    /// Recomputes committed, draft, pending, and model-view signals.
    pub fn refresh(&self) {
        #[cfg(test)]
        self.refresh_count.update(|count| *count += 1);
        let field = self.state.get().model.clone();
        let committed = field.get();
        let draft = field.draft();
        self.committed_signal.set(field.get());
        self.draft_signal.set(draft.clone());
        self.pending_signal.set(field.pending());
        let view = self.view_signal.get();
        T::update_view(&view, &committed, &draft);
    }

    fn rebase_pending_snapshots(&self) {
        let field = self.state.get().model.clone();
        let committed = field.get();
        field.rebase_pending(&committed, T::rebase_pending);
    }
}

/// A process-scoped transaction. Its process identity is never handled by the view.
#[derive(Clone, Copy)]
pub struct Transaction<T: LiminalModel> {
    store: Store<T>,
    process: ProcessId,
    pending: bool,
}

impl<T> Transaction<T>
where
    T: LiminalModel,
{
    /// Commits this transaction if it created a pending annotation.
    pub fn commit(self) -> Option<T> {
        if self.pending {
            self.store.commit_process(self.process)
        } else {
            None
        }
    }

    /// Removes this transaction's annotation without committing it.
    pub fn rollback(self) -> bool {
        self.store.rollback_process(self.process)
    }
}

/// Create a signal-backed store inside a Leptos component or hook.
fn create_store<T>(initial: T) -> Store<T>
where
    T: LiminalModel,
{
    let state = Arc::new(State::new(initial));
    let field = state.model.clone();
    let committed = field.get();
    let draft = field.draft();
    Store {
        state: RwSignal::new(state),
        latest: RwSignal::new(None),
        committed_signal: RwSignal::new(committed.clone()),
        draft_signal: RwSignal::new(draft.clone()),
        pending_signal: RwSignal::new(field.pending()),
        view_signal: RwSignal::new(T::view(&committed, &draft)),
        #[cfg(test)]
        refresh_count: RwSignal::new(0),
    }
}

/// Creates a reactive model view and action factory for a Leptos component.
pub fn store<T>(initial: T) -> (T::View, ActionFactory<T>)
where
    T: LiminalModel,
{
    let store = create_store(initial);
    let model = store.model();
    let action = Box::new(move |mut body: ActionBody<T>| {
        let store = store;
        Box::new(move |argument| {
            ::leptos::task::spawn_local(body(store, argument));
        }) as ActionRunner
    });
    (model, action)
}

/// Creates the lower-level signal-backed store API.
pub fn new<T>(initial: T) -> Store<T>
where
    T: LiminalModel,
{
    create_store(initial)
}

/// Adapts a thread-safe field into independently readable Leptos signals.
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

#[cfg(test)]
mod tests {
    use super::create_store as new;
    use crate::view::routine;
    use crate::{Op, Store};
    use ::leptos::prelude::Owner;
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

    #[derive(Clone, PartialEq, Store)]
    struct Model {
        count: i64,
        name: String,
        date: Option<String>,
        user: User,
    }

    #[derive(Clone, PartialEq, Store)]
    struct User {
        profile: Profile,
    }

    #[derive(Clone, PartialEq, Store)]
    struct Profile {
        name: String,
    }

    fn block_on<F: Future>(mut future: F) -> F::Output {
        fn no_op(_: *const ()) {}
        fn clone(_: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, no_op, no_op, no_op);

        let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
        let mut context = Context::from_waker(&waker);
        let mut future = unsafe { Pin::new_unchecked(&mut future) };

        loop {
            match future.as_mut().poll(&mut context) {
                Poll::Ready(value) => return value,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[test]
    fn action_batches_each_await_segment_once() {
        let owner = Owner::new();
        owner.set();

        let store = new(Model {
            count: 0,
            name: "Miso".into(),
            date: None,
            user: User {
                profile: Profile {
                    name: "Miso".into(),
                },
            },
        });
        let view = store.model();

        let mut action = store.action(routine! {
            model.count += Op::Update(1);
            model.name.push('!');
            model.date = Some("pending".into());

            std::future::ready(()).await;

            model.count += 1;
            model.name.push('!');
            model.date = Some("settled".into());
        });

        block_on(action(String::new()));

        assert_eq!(store.refresh_count(), 2);
        assert_eq!(store.draft().count, 2);
        assert_eq!(store.draft().name, "Miso!!");
        assert_eq!(store.draft().date, Some("settled".into()));
        assert_eq!(view.count.get(), 2);
    }

    #[test]
    fn nested_models_are_read_reactively_as_part_of_the_parent_field() {
        let owner = Owner::new();
        owner.set();

        let store = new(Model {
            count: 0,
            name: "Miso".into(),
            date: None,
            user: User {
                profile: Profile {
                    name: "Miso".into(),
                },
            },
        });
        let view = store.model();

        assert_eq!(view.user.get().profile.name, "Miso");

        let mut action = store.action(routine! {
            model.user.profile.name = "James".into();
        });
        block_on(action(String::new()));

        assert_eq!(view.user.get().profile.name, "James");
        assert_eq!(store.draft().user.profile.name, "James");
        assert_eq!(store.refresh_count(), 1);
    }
}
