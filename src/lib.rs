//! Liminal keeps committed state and pending intent side by side.
//!
//! A field's [`Field::draft`] is the most recently annotated pending value,
//! falling back to the committed value when no annotations remain.

use ::leptos::prelude::{Get, Set};
use indexmap::IndexMap;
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
macro_rules! pending {
    ($model:ident.$field:ident) => {
        $model.$field.pending().get()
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
    ($model:ident.$field:ident) => { $crate::pending!($model.$field) };
}

#[macro_export]
macro_rules! adding {
    ($model:ident.$field:ident) => { $crate::pending!($model.$field) };
}

#[macro_export]
macro_rules! removing {
    ($model:ident.$field:ident) => { $crate::pending!($model.$field) };
}

#[macro_export]
macro_rules! replacing {
    ($model:ident.$field:ident) => { $crate::pending!($model.$field) };
}

#[macro_export]
macro_rules! moving {
    ($model:ident.$field:ident) => { $crate::pending!($model.$field) };
}

#[macro_export]
macro_rules! sorting {
    ($model:ident.$field:ident) => { $crate::pending!($model.$field) };
}

pub mod op {
    pub use crate::{adding, moving, pending, removing, replacing, sorting, updating};
}

pub mod view {
    pub use crate::{is, read, routine};
}

pub type ProcessId = u64;

#[macro_export]
macro_rules! produce {
    ($store:expr, |$draft:ident| $body:block) => {{
        $store.produce(|$draft| $body)
    }};
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op<T = ()> {
    Add,
    Remove,
    Update(T),
    Replace,
    Move,
    Sort,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DraftField<T> {
    value: T,
    pending: bool,
}

impl<T> DraftField<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            pending: false,
        }
    }
    pub fn into_value(self) -> T {
        self.value
    }

    pub fn is_pending(&self) -> bool {
        self.pending
    }

    pub fn write(&mut self) -> &mut T {
        &mut self.value
    }

    pub fn update<F>(&mut self, mutate: F)
    where
        F: FnOnce(&mut T),
    {
        mutate(&mut self.value);
    }

    pub fn try_update<F, R>(&mut self, mutate: F) -> R
    where
        F: FnOnce(&mut T) -> R,
    {
        mutate(&mut self.value)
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
            self.pending = true;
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
            self.pending = true;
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
    pub fn pending(&self) -> ::leptos::prelude::ReadSignal<bool> {
        self.pending
    }
    pub fn get(&self) -> T {
        self.value.get()
    }
    pub fn update(&self, value: T, pending: bool) {
        self.set_value.set(value);
        self.set_pending.set(pending);
    }
}

pub trait LiminalModel: Clone + Send + Sync + 'static {
    type View: Clone + Send + Sync + 'static;
    type Draft;
    fn draft(&self) -> Self::Draft;
    fn finish(draft: Self::Draft) -> Self;
    fn has_pending(draft: &Self::Draft) -> bool;
    fn view(committed: &Self, draft: &Self) -> Self::View;
    fn update_view(view: &Self::View, committed: &Self, draft: &Self);
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Annotation<T> {
    pub op: Op,
    pub value: T,
}

#[derive(Debug)]
pub struct Field<T> {
    committed: RwLock<T>,
    pending: RwLock<IndexMap<ProcessId, Annotation<T>>>,
}

impl<T> Field<T> {
    pub fn new(committed: T) -> Self {
        Self {
            committed: RwLock::new(committed),
            pending: RwLock::new(IndexMap::new()),
        }
    }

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

    pub fn pending(&self) -> bool {
        !self.pending.read().unwrap().is_empty()
    }
    pub fn pending_count(&self) -> usize {
        self.pending.read().unwrap().len()
    }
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

    pub fn commit(&self, process: ProcessId) -> Option<T>
    where
        T: Clone,
    {
        let annotation = self.pending.write().unwrap().shift_remove(&process)?;
        *self.committed.write().unwrap() = annotation.value.clone();
        Some(annotation.value)
    }

    pub fn replace(&self, value: T) {
        *self.committed.write().unwrap() = value;
    }

    pub fn replace_and_clear(&self, value: T) {
        *self.committed.write().unwrap() = value;
        self.pending.write().unwrap().clear();
    }

    pub fn replace_for(&self, process: ProcessId, value: T) {
        self.pending.write().unwrap().shift_remove(&process);
        *self.committed.write().unwrap() = value;
    }

    pub fn rollback(&self, process: ProcessId) -> bool {
        self.pending
            .write()
            .unwrap()
            .shift_remove(&process)
            .is_some()
    }
}

pub mod leptos;
pub use leptos::{new, store, ActionBody, ActionFuture, ActionRunner, Store, Transaction};
pub use liminal_macros::{routine, Liminal};

#[derive(Debug)]
pub struct State<T> {
    next_process: AtomicU64,
    pub model: Arc<Field<T>>,
}

impl<T> State<T> {
    pub fn new(committed: T) -> Self {
        Self {
            next_process: AtomicU64::new(1),
            model: Arc::new(Field::new(committed)),
        }
    }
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
}
