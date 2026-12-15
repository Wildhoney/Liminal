//! Liminal keeps committed state and pending intent side by side.
//!
//! A field's [`Field::draft`] is the most recently annotated pending value,
//! falling back to the committed value when no annotations remain.

use indexmap::IndexMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

pub type ProcessId = u64;

/// A value explicitly marked as provisional.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pending<T>(pub T);

pub fn pending<T>(value: T) -> Pending<T> {
    Pending(value)
}

#[macro_export]
macro_rules! pending {
    ($value:expr) => {
        $crate::pending($value)
    };
}

#[macro_export]
macro_rules! produce {
    ($field:expr, $process:expr, $op:expr, $value:expr) => {
        $field.annotate_pending($process, $op, $crate::pending!($value))
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    Add,
    Remove,
    Update,
    Replace,
    Move,
    Sort,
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
    pub fn is(&self, op: Op) -> bool {
        self.pending.read().unwrap().values().any(|a| a.op == op)
    }

    /// Add or replace an annotation. Re-inserting moves this process to the end.
    pub fn annotate(&self, process: ProcessId, op: Op, value: T) {
        let mut pending = self.pending.write().unwrap();
        pending.shift_remove(&process);
        pending.insert(process, Annotation { op, value });
    }

    pub fn annotate_pending(&self, process: ProcessId, op: Op, value: Pending<T>) {
        self.annotate(process, op, value.0);
    }

    pub fn commit(&self, process: ProcessId) -> Option<T>
    where
        T: Clone,
    {
        let annotation = self.pending.write().unwrap().shift_remove(&process)?;
        *self.committed.write().unwrap() = annotation.value.clone();
        Some(annotation.value)
    }

    pub fn rollback(&self, process: ProcessId) -> bool {
        self.pending
            .write()
            .unwrap()
            .shift_remove(&process)
            .is_some()
    }
}

#[cfg(feature = "leptos")]
pub mod leptos;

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
        let a = state.process();
        let b = state.process();
        state.model.annotate(a, Op::Update, 31);
        state.model.annotate(b, Op::Update, 32);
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
        state.model.annotate(a, Op::Update, "a1");
        state.model.annotate(b, Op::Update, "b1");
        state.model.annotate(a, Op::Update, "a2");
        assert_eq!(state.model.draft(), "a2");
        assert_eq!(state.model.draft_for(b), Some("b1"));
    }
}
