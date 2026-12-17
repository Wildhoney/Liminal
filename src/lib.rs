//! Liminal keeps committed state and pending intent side by side.
//!
//! A field's [`Field::draft`] is the most recently annotated pending value,
//! falling back to the committed value when no annotations remain.

use ::leptos::prelude::{Get, Set};
use indexmap::{IndexMap, IndexSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

extern crate self as liminal;

#[macro_export]
macro_rules! read {
    ($model:ident.$field:ident.$($tail:tt)+) => {
        move || $model.$field.get().$($tail)+
    };
    ($model:ident.$field:ident) => {
        move || $model.$field.get()
    };
    ($expression:expr) => {
        move || $expression
    };
}

#[macro_export]
macro_rules! handler {
    ($action:expr) => {
        move |_| ($action)(String::new())
    };
    ($action:expr, $argument:expr) => {{
        let action = ($action).clone();
        move |_| ((**action).borrow_mut())($argument.clone())
    }};
}

#[macro_export]
macro_rules! action {
    ($action:expr) => {{
        let action = ($action).clone();
        ::leptos::prelude::Callback::new(move |_| {
            ((**action).borrow_mut())(String::new());
        })
    }};
    ($action:expr, $argument:ty) => {{
        let action = ($action).clone();
        ::leptos::prelude::Callback::new(move |value: $argument| {
            ((**action).borrow_mut())(value.to_string());
        })
    }};
}

#[macro_export]
macro_rules! shared {
    ($action:expr) => {
        ::std::sync::Arc::new($crate::SendWrapper::new(::std::rc::Rc::new(
            ::std::cell::RefCell::new($action),
        )))
    };
}

#[macro_export]
macro_rules! pending {
    ($model:ident.$field:ident) => {
        $model.$field.pending().get()
    };
    ($item:ident()) => {
        $crate::LiminalItem::is_pending(&$item())
    };
    ($item:ident) => {
        $crate::LiminalItem::is_pending(&$item)
    };
    ($field:expr) => {
        $field.pending().get()
    };
}

#[macro_export]
macro_rules! set_pending {
    ($model:ident.$field:ident, $item:ident, |$existing:ident| $predicate:expr) => {
        $model.$field.mark_where($crate::Op::Update(()), |$existing| $predicate)
    };
    ($ty:ident { $( $field:ident $( : $value:expr )? ),* $(,)? }) => {
        $crate::LiminalItem::with_operation(
            $ty {
                $( $field $( : $value )? ),*,
                __liminal_operations: $crate::OperationSet::new(),
            },
            $crate::Op::Update(()),
        )
    };
    ($item:ident) => { $crate::LiminalItem::with_operation($item, $crate::Op::Update(())) };
    ($value:expr) => { $crate::LiminalItem::with_operation($value, $crate::Op::Update(())) };
    () => {
        $crate::Op::Update(())
    };
}

#[macro_export]
macro_rules! is {
    ($model:ident.$field:ident.$method:ident($($args:tt)*), $($children:tt)*) => {
        move || {
            if $model.$field.get().$method($($args)*) {
                Some(::leptos::view! { $($children)* })
            } else {
                None
            }
        }
    };
    ($when:expr, $($children:tt)*) => {
        move || {
            if $when {
                Some(::leptos::view! { $($children)* })
            } else {
                None
            }
        }
    };
}

#[macro_export]
macro_rules! updating {
    ($model:ident.$field:ident) => {
        $crate::pending!($model.$field)
    };
}

#[macro_export]
macro_rules! set_updating {
    ($model:ident.$field:ident, $item:ident, |$existing:ident| $predicate:expr) => {
        $model.$field.mark_where($crate::Op::Update(()), |$existing| $predicate)
    };
    ($ty:ident { $( $field:ident $( : $value:expr )? ),* $(,)? }) => {
        $crate::LiminalItem::with_operation(
            $ty {
                $( $field $( : $value )? ),*,
                __liminal_operations: $crate::OperationSet::new(),
            },
            $crate::Op::Update(()),
        )
    };
    ($item:ident) => { $crate::LiminalItem::with_operation($item, $crate::Op::Update(())) };
    ($value:expr) => { $crate::Op::Update($value) };
    () => {
        $crate::Op::Update(())
    };
}

#[macro_export]
macro_rules! adding {
    () => {
        $crate::Op::Adding(())
    };
    ($model:ident.$field:ident) => {
        $crate::pending!($model.$field)
    };
    ($item:ident) => {
        $crate::LiminalItem::has_operation(&$item, $crate::Op::Adding(()))
    };
    ($value:expr) => {
        $crate::Op::Adding($value)
    };
}

#[macro_export]
macro_rules! set_adding {
    ($model:ident.$field:ident, $ty:ident { $( $member:ident $( : $value:expr )? ),* $(,)? }) => {
        $model.$field.add($crate::LiminalItem::with_operation(
            $ty {
                $( $member $( : $value )? ),*,
                __liminal_operations: $crate::OperationSet::new(),
            },
            $crate::Op::Adding(()),
        ));
    };
    ($ty:ident { $( $field:ident $( : $value:expr )? ),* $(,)? }) => {
        $crate::LiminalItem::with_operation(
            $ty {
                $( $field $( : $value )? ),*,
                __liminal_operations: $crate::OperationSet::new(),
            },
            $crate::Op::Adding(()),
        )
    };
    ($item:ident) => { $crate::LiminalItem::with_operation($item, $crate::Op::Adding(())) };
    ($value:expr) => { $crate::LiminalItem::with_operation($value, $crate::Op::Adding(())) };
}

#[macro_export]
macro_rules! removing {
    ($model:ident.$field:ident) => {
        $crate::pending!($model.$field)
    };
    ($item:ident) => {
        $crate::LiminalItem::has_operation(&$item, $crate::Op::Removing)
    };
}

#[macro_export]
macro_rules! set_removing {
    ($model:ident.$field:ident, $item:ident, |$existing:ident| $predicate:expr) => {
        $model.$field.mark_where($crate::Op::Removing, |$existing| $predicate)
    };
    ($ty:ident { $( $field:ident $( : $value:expr )? ),* $(,)? }) => {
        $crate::LiminalItem::with_operation(
            $ty {
                $( $field $( : $value )? ),*,
                __liminal_operations: $crate::OperationSet::new(),
            },
            $crate::Op::Removing,
        )
    };
    ($item:ident) => {
        $crate::LiminalItem::with_operation($item, $crate::Op::Removing)
    };
    ($value:expr) => {
        $crate::LiminalItem::with_operation($value, $crate::Op::Removing)
    };
    () => {
        $crate::Op::Removing
    };
}

#[macro_export]
macro_rules! replacing {
    ($model:ident.$field:ident) => {
        $crate::pending!($model.$field)
    };
}

#[macro_export]
macro_rules! moving {
    ($model:ident.$field:ident) => {
        $crate::pending!($model.$field)
    };
}

#[macro_export]
macro_rules! sorting {
    ($model:ident.$field:ident) => {
        $crate::pending!($model.$field)
    };
}

pub mod op {
    pub use crate::{
        adding, moving, pending, removing, replacing, set_adding as add,
        set_pending as pending_set, set_removing as remove, set_updating as update, sorting,
        updating,
    };

    pub mod is {
        pub use crate::{adding, moving, pending, removing, replacing, sorting, updating};
    }

    pub mod set {
        pub use crate::{
            set_adding as adding, set_pending as pending, set_removing as removing,
            set_updating as updating,
        };
    }
}

pub mod view {
    pub use crate::{action, handler, id, is, read, routine, shared};
}

#[macro_export]
macro_rules! id {
    () => {{
        let symbol = ::js_sys::Symbol::for_(&format!("liminal-{}", ::js_sys::Math::random()));
        String::from(symbol.to_string())
    }};
}

/// Identifies one independently settling process.
pub type ProcessId = u64;

#[macro_export]
macro_rules! produce {
    ($store:expr, |$draft:ident| $body:block) => {{
        $store.produce(|$draft| $body)
    }};
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op<T = ()> {
    /// A committed insertion operation.
    Add,
    /// An optimistic insertion carrying a value.
    Adding(T),
    /// A committed removal operation.
    Remove,
    /// An optimistic removal operation.
    Removing,
    /// An optimistic update carrying a value.
    Update(T),
    /// Replaces the current value.
    Replace,
    /// Reorders a collection.
    Move,
    /// Sorts a collection.
    Sort,
}

/// A mutable model field with a value and ordered pending operations.
#[derive(Clone, Debug, PartialEq)]
pub struct DraftField<T> {
    value: T,
    operations: OperationSet,
}

impl<T> DraftField<T> {
    /// Creates a settled field containing `value`.
    pub fn new(value: T) -> Self {
        Self {
            value,
            operations: OperationSet::new(),
        }
    }
    /// Extracts the underlying value and discards field metadata.
    pub fn into_value(self) -> T {
        self.value
    }

    /// Clones the current field value.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.value.clone()
    }

    /// Returns whether this field has pending operations.
    pub fn is_pending(&self) -> bool {
        !self.operations.is_empty()
    }

    /// Returns the field's ordered operation registry.
    pub fn operations(&self) -> &OperationSet {
        &self.operations
    }

    fn mark(&mut self, operation: Op) {
        self.operations.insert(operation);
    }

    fn clear_operations(&mut self) {
        self.operations = OperationSet::new();
    }

    /// Returns a mutable reference to the field value.
    pub fn write(&mut self) -> &mut T {
        &mut self.value
    }

    /// Mutates the value in place.
    pub fn update<F>(&mut self, mutate: F)
    where
        F: FnOnce(&mut T),
    {
        mutate(&mut self.value);
    }

    /// Mutates the value and returns the closure result.
    pub fn try_update<F, R>(&mut self, mutate: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        mutate(&mut self.value)
    }

    /// Applies either a committed value or an optimistic operation.
    ///
    /// This is the target of assignments generated by `routine!`, allowing
    /// both `model.field = value` and `model.field = op::update!(value)` to use
    /// the same surface syntax.
    pub fn assign<V>(&mut self, value: V)
    where
        V: AssignValue<T>,
    {
        value.assign_to(self);
    }
}

impl<T: LiminalItem> DraftField<Vec<T>> {
    /// Appends an item while preserving its hidden operation marker.
    ///
    /// A marked item (for example `op::add!(item)`) keeps the
    /// collection draft optimistic without requiring a clone-and-assign cycle.
    pub fn push(&mut self, value: T) {
        if value.is_pending() {
            self.mark(Op::Adding(()));
        }
        self.value.push(value);
    }

    /// Appends an item to a vector field.
    pub fn add(&mut self, value: T) {
        self.push(value);
    }

    /// Replaces the first vector item matching `predicate`.
    pub fn update_where<F>(&mut self, value: T, predicate: F)
    where
        F: FnMut(&T) -> bool,
    {
        if let Some(position) = self.value.iter().position(predicate) {
            if value.is_pending() {
                self.mark(Op::Update(()));
            } else {
                self.clear_operations();
            }
            self.value[position] = value;
        }
    }

    /// Marks the first vector item matching `predicate`.
    pub fn mark_where<F>(&mut self, operation: Op, predicate: F)
    where
        F: FnMut(&T) -> bool,
    {
        if let Some(position) = self.value.iter().position(predicate) {
            self.value[position] = self.value[position].clone().with_operation(operation);
            self.mark(operation);
        }
    }

    /// Removes an item, or keeps it marked when it carries `Removing`.
    pub fn remove(&mut self, item: T) -> Option<T> {
        let position = self
            .value
            .iter()
            .position(|current| current.same_item(&item))?;
        if item.has_operation(Op::Removing) {
            self.mark(Op::Removing);
            self.value[position] = item;
            None
        } else {
            Some(self.value.remove(position))
        }
    }

    /// Removes the first vector item matching `predicate`.
    pub fn remove_where<F>(&mut self, predicate: F) -> Option<T>
    where
        F: FnMut(&T) -> bool,
    {
        let position = self.value.iter().position(predicate)?;
        Some(self.value.remove(position))
    }
}

impl<T> DraftField<IndexSet<T>>
where
    T: LiminalItem + Eq + std::hash::Hash,
{
    /// Inserts an item without changing the order of an existing identity.
    pub fn insert(&mut self, value: T) -> bool {
        if value.is_pending() {
            self.mark(Op::Adding(()));
        }
        if let Some(position) = self.value.get_index_of(&value) {
            self.value.shift_remove_index(position);
            self.value.shift_insert(position, value);
            false
        } else {
            self.value.insert(value)
        }
    }

    /// Replaces the first indexed-set item matching `predicate`.
    pub fn update_where<F>(&mut self, value: T, predicate: F)
    where
        F: FnMut(&T) -> bool,
    {
        if let Some(position) = self.value.iter().position(predicate) {
            if value.is_pending() {
                self.mark(Op::Update(()));
            } else {
                self.clear_operations();
            }
            self.value.shift_remove_index(position);
            self.value.shift_insert(position, value);
        }
    }

    /// Marks the first indexed-set item matching `predicate`.
    pub fn mark_where<F>(&mut self, operation: Op, predicate: F)
    where
        F: FnMut(&T) -> bool,
    {
        if let Some(position) = self.value.iter().position(predicate) {
            let marked = self
                .value
                .get_index(position)
                .unwrap()
                .clone()
                .with_operation(operation);
            self.value.shift_remove_index(position);
            self.value.shift_insert(position, marked);
            self.mark(operation);
        }
    }

    /// Removes an indexed-set item, or keeps it marked when pending removal.
    pub fn remove(&mut self, item: T) -> Option<T> {
        let position = self.value.get_index_of(&item)?;
        if item.has_operation(Op::Removing) {
            self.mark(Op::Removing);
            self.value.shift_remove_index(position);
            self.value.shift_insert(position, item);
            None
        } else {
            self.value.shift_remove_index(position)
        }
    }

    /// Removes the first indexed-set item matching `predicate`.
    pub fn remove_where<F>(&mut self, predicate: F) -> Option<T>
    where
        F: FnMut(&T) -> bool,
    {
        let position = self.value.iter().position(predicate)?;
        self.value.shift_remove_index(position)
    }
}

/// Reorders pending indexed-set values to match the committed collection.
pub fn rebase_index_set<T>(committed: &IndexSet<T>, pending: &mut IndexSet<T>)
where
    T: LiminalItem + Eq + std::hash::Hash,
{
    let mut rebased = IndexSet::new();

    // Keep the pending operation markers, but take ordering and settled field
    // values from the committed collection. This makes sorting visible through
    // `.draft()` while an add/remove annotation is still outstanding.
    for value in committed {
        if pending.iter().any(|item| value.same_item(item)) {
            rebased.insert(value.clone());
        }
    }

    // Pending additions do not exist in the committed collection yet, so keep
    // them at the end in their existing order.
    for item in pending.iter() {
        if !committed.iter().any(|value| value.same_item(item)) {
            rebased.insert(item.clone());
        }
    }

    *pending = rebased;
}

pub trait AssignValue<T> {
    /// Applies this value or operation to a draft field.
    fn assign_to(self, field: &mut DraftField<T>);
}

/// The ordered set of distinct operations affecting a field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperationSet {
    values: Vec<Op>,
}

pub trait LiminalItem: Sized + Clone + PartialEq {
    /// Returns the item with `operation` recorded.
    fn with_operation(self, operation: Op) -> Self;
    /// Tests whether this item carries `operation`.
    fn has_operation(&self, operation: Op) -> bool;
    /// Removes all hidden operation metadata from this item.
    fn without_operations(self) -> Self;

    fn same_item(&self, other: &Self) -> bool {
        self.clone().without_operations() == other.clone().without_operations()
    }

    fn is_pending(&self) -> bool {
        self.has_operation(Op::Update(()))
            || self.has_operation(Op::Adding(()))
            || self.has_operation(Op::Removing)
    }
}

impl OperationSet {
    /// Creates an empty operation set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an operation if it is not already present.
    pub fn insert(&mut self, operation: Op) {
        if !self.values.contains(&operation) {
            self.values.push(operation);
        }
    }

    /// Tests whether an operation is present.
    pub fn contains(&self, operation: Op) -> bool {
        self.values.contains(&operation)
    }

    /// Returns whether no operations are recorded.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

impl<T> AssignValue<T> for T {
    fn assign_to(self, field: &mut DraftField<T>) {
        field.value = self;
        field.clear_operations();
    }
}

impl<T> AssignValue<T> for Op<T> {
    fn assign_to(self, field: &mut DraftField<T>) {
        if let Op::Update(value) | Op::Adding(value) = self {
            field.value = value;
            field.mark(Op::Update(()));
        }
    }
}

impl<T> std::ops::Deref for DraftField<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> std::ops::DerefMut for DraftField<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.value
    }
}

impl<T> std::ops::AddAssign<T> for DraftField<T>
where
    T: std::ops::AddAssign<T>,
{
    fn add_assign(&mut self, rhs: T) {
        self.value += rhs;
    }
}

impl<T> std::ops::SubAssign<T> for DraftField<T>
where
    T: std::ops::SubAssign<T>,
{
    fn sub_assign(&mut self, rhs: T) {
        self.value -= rhs;
    }
}

impl<T> std::ops::AddAssign<Op<T>> for DraftField<T>
where
    T: std::ops::AddAssign<T>,
{
    fn add_assign(&mut self, rhs: Op<T>) {
        if let Op::Update(value) = rhs {
            self.value += value;
            self.mark(Op::Update(()));
        }
    }
}

impl<T> std::ops::SubAssign<Op<T>> for DraftField<T>
where
    T: std::ops::SubAssign<T>,
{
    fn sub_assign(&mut self, rhs: Op<T>) {
        if let Op::Update(value) = rhs {
            self.value -= value;
            self.mark(Op::Update(()));
        }
    }
}

pub struct Tracked<T> {
    value: ::leptos::prelude::ReadSignal<T>,
    pending: ::leptos::prelude::ReadSignal<bool>,
    set_value: ::leptos::prelude::WriteSignal<T>,
    set_pending: ::leptos::prelude::WriteSignal<bool>,
}

impl<T> Copy for Tracked<T> {}

impl<T> Clone for Tracked<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + Send + Sync + 'static> Tracked<T> {
    /// Creates a reactive value with its initial pending state.
    pub fn new(value: T, pending: bool) -> Self {
        let (value, set_value) = ::leptos::prelude::signal(value);
        let (pending, set_pending) = ::leptos::prelude::signal(pending);
        Self {
            value,
            pending,
            set_value,
            set_pending,
        }
    }
    /// Returns the reactive pending-state signal.
    pub fn pending(&self) -> ::leptos::prelude::ReadSignal<bool> {
        self.pending
    }
    /// Reads the current reactive value.
    pub fn get(&self) -> T {
        self.value.get()
    }
    /// Replaces the value and pending state for subscribers.
    pub fn update(&self, value: T, pending: bool) {
        self.set_value.set(value);
        self.set_pending.set(pending);
    }
}

pub trait LiminalModel: Clone + Send + Sync + 'static {
    type View: Clone + Send + Sync + 'static;
    type Draft;
    /// Creates a mutable draft from the model.
    fn draft(&self) -> Self::Draft;
    /// Converts a completed draft back into the model.
    fn finish(draft: Self::Draft) -> Self;
    /// Reports whether any draft field or item is pending.
    fn has_pending(draft: &Self::Draft) -> bool;
    /// Creates the reactive view for committed and draft values.
    fn view(committed: &Self, draft: &Self) -> Self::View;
    /// Updates an existing reactive view in place.
    fn update_view(view: &Self::View, committed: &Self, draft: &Self);
    /// Rebases pending collection values after a committed update.
    fn rebase_pending(committed: &Self, pending: &mut Self);
}

/// A value annotated by a process and operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Annotation<T> {
    /// The operation associated with the annotation.
    pub op: Op,
    /// The annotated value.
    pub value: T,
}

/// Thread-safe committed state and ordered pending annotations.
#[derive(Debug)]
pub struct Field<T> {
    committed: RwLock<T>,
    pending: RwLock<IndexMap<ProcessId, Annotation<T>>>,
}

impl<T> Field<T> {
    /// Creates a field with an initially committed value.
    pub fn new(committed: T) -> Self {
        Self {
            committed: RwLock::new(committed),
            pending: RwLock::new(IndexMap::new()),
        }
    }

    /// Returns the committed value.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.committed.read().unwrap().clone()
    }

    /// Returns the latest pending value, or the committed value when settled.
    pub fn draft(&self) -> T
    where
        T: Clone,
    {
        self.pending
            .read()
            .unwrap()
            .last()
            .map(|(_, a)| a.value.clone())
            .unwrap_or_else(|| self.get())
    }

    /// Returns the value annotated by one process, if present.
    pub fn draft_for(&self, process: ProcessId) -> Option<T>
    where
        T: Clone,
    {
        self.pending
            .read()
            .unwrap()
            .get(&process)
            .map(|a| a.value.clone())
    }

    /// Returns whether any annotation remains pending.
    pub fn pending(&self) -> bool {
        !self.pending.read().unwrap().is_empty()
    }
    /// Returns the number of pending annotations.
    pub fn pending_count(&self) -> usize {
        self.pending.read().unwrap().len()
    }
    /// Tests whether any pending annotation has the supplied operation kind.
    pub fn is(&self, op: Op<()>) -> bool {
        self.pending
            .read()
            .unwrap()
            .values()
            .any(|a| std::mem::discriminant(&a.op) == std::mem::discriminant(&op))
    }

    /// Add or replace an update annotation. Re-inserting moves this process to the end.
    pub fn annotate(&self, process: ProcessId, value: T) {
        self.annotate_with(process, value, Op::Update(()));
    }

    /// Add or replace an annotation with an explicit operation.
    pub fn annotate_with(&self, process: ProcessId, value: T, op: Op<()>) {
        let mut pending = self.pending.write().unwrap();
        pending.shift_remove(&process);
        pending.insert(process, Annotation { op, value });
    }

    /// Commits and removes one process annotation.
    pub fn commit(&self, process: ProcessId) -> Option<T>
    where
        T: Clone,
    {
        let annotation = self.pending.write().unwrap().shift_remove(&process)?;
        *self.committed.write().unwrap() = annotation.value.clone();
        Some(annotation.value)
    }

    /// Applies a rebasing function to every pending annotation.
    pub fn rebase_pending<F>(&self, committed: &T, rebase: F)
    where
        F: Fn(&T, &mut T),
    {
        let mut pending = self.pending.write().unwrap();
        for annotation in pending.values_mut() {
            rebase(committed, &mut annotation.value);
        }
    }

    /// Replaces committed state without clearing annotations.
    pub fn replace(&self, value: T) {
        *self.committed.write().unwrap() = value;
    }

    /// Replaces committed state and clears all annotations.
    pub fn replace_and_clear(&self, value: T) {
        *self.committed.write().unwrap() = value;
        self.pending.write().unwrap().clear();
    }

    /// Replaces committed state while removing one process annotation.
    pub fn replace_for(&self, process: ProcessId, value: T) {
        self.pending.write().unwrap().shift_remove(&process);
        *self.committed.write().unwrap() = value;
    }

    /// Rolls back one process annotation.
    pub fn rollback(&self, process: ProcessId) -> bool {
        self.pending
            .write()
            .unwrap()
            .shift_remove(&process)
            .is_some()
    }
}

pub mod leptos;
pub use leptos::{
    new, store, ActionBody, ActionFactory, ActionFuture, ActionRunner, SharedActionRunner, Store,
    Transaction,
};
pub use liminal_macros::{entity, item, routine, Store};
pub use send_wrapper::SendWrapper;

#[derive(Debug)]
pub struct State<T> {
    next_process: AtomicU64,
    pub model: Arc<Field<T>>,
}

impl<T> State<T> {
    /// Creates state with a committed model and fresh process IDs.
    pub fn new(committed: T) -> Self {
        Self {
            next_process: AtomicU64::new(1),
            model: Arc::new(Field::new(committed)),
        }
    }
    /// Allocates the next process identity.
    pub fn process(&self) -> ProcessId {
        self.next_process.fetch_add(1, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_uses_latest_pending_annotation() {
        let state = State::new(30_u64);
        assert_eq!(state.model.draft(), 30);
        let a = state.process();
        let b = state.process();
        state.model.annotate(a, 31);
        state.model.annotate(b, 32);
        assert_eq!(state.model.get(), 30);
        assert_eq!(state.model.draft(), 32);
        assert!(state.model.pending());
        state.model.commit(b);
        assert_eq!(state.model.get(), 32);
        assert_eq!(state.model.draft(), 31);
        state.model.rollback(a);
        assert_eq!(state.model.draft(), 32);
    }

    #[test]
    fn reannotating_a_process_moves_it_to_the_end() {
        let state = State::new("settled");
        let a = state.process();
        let b = state.process();
        state.model.annotate(a, "a1");
        state.model.annotate(b, "b1");
        state.model.annotate(a, "a2");
        assert_eq!(state.model.draft(), "a2");
        assert_eq!(state.model.draft_for(b), Some("b1"));
    }

    #[test]
    fn draft_field_supports_leptos_style_mutation_methods() {
        let mut field = DraftField::new(vec![1, 2]);
        field.write().push(3);
        field.update(|values| values.push(4));
        let removed = field.try_update(|values| values.pop());
        field.update(|values| *values = vec![removed.unwrap(), 5]);
        assert_eq!(*field, vec![4, 5]);
    }

    #[test]
    fn operation_set_deduplicates_markers_and_tracks_each_kind() {
        let mut operations = OperationSet::new();
        operations.insert(Op::Adding(()));
        operations.insert(Op::Adding(()));
        operations.insert(Op::Removing);

        assert!(operations.contains(Op::Adding(())));
        assert!(operations.contains(Op::Removing));
        assert!(!operations.contains(Op::Update(())));
        assert!(!operations.is_empty());
        assert_eq!(operations.values.len(), 2);
    }
}
