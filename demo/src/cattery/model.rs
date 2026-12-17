use indexmap::IndexSet;
use liminal::Store;
use std::hash::{Hash, Hasher};

#[liminal::entity]
#[derive(Clone)]
pub struct Cat {
    pub id: String,
    pub name: String,
    pub image: String,
    pub preferences: Preferences,
}

#[derive(Clone, PartialEq)]
pub struct Preferences {
    pub favourite: bool,
}

impl Cat {
    pub fn empty(id: String) -> Self {
        Self::new(
            id,
            "—".into(),
            Placeholders::new().empty.into(),
            Preferences { favourite: false },
        )
    }
}

impl PartialEq for Cat {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Cat {}

impl Hash for Cat {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[derive(Clone, PartialEq, Store)]
pub struct Model {
    pub cats: IndexSet<Cat>,
}

#[derive(Clone, Copy)]
pub struct Placeholders {
    pub logo: &'static str,
    pub empty: &'static str,
}

impl Placeholders {
    pub const fn new() -> Self {
        Self {
            logo: "assets/liminal-cats.png",
            empty: "assets/cat-placeholder.svg",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use liminal::op;
    use liminal::DraftField;

    fn cat() -> Cat {
        Cat::new(
            "cat-1".into(),
            "Miso".into(),
            "cat.jpg".into(),
            Preferences { favourite: false },
        )
    }

    #[test]
    fn empty_cat_uses_the_placeholder_name_and_image() {
        let cat = Cat::empty("cat-1".into());

        assert_eq!(cat.id, "cat-1");
        assert_eq!(cat.name, "—");
        assert_eq!(cat.image, Placeholders::new().empty);
    }

    #[test]
    fn item_markers_are_hidden_from_the_model_shape() {
        let pending = op::pending_set!(cat());
        let adding = op::add!(cat());
        let removing = op::remove!(cat());

        assert!(op::pending!(pending));
        assert!(op::adding!(adding));
        assert!(op::removing!(removing));
        assert!(!op::pending!(cat()));
    }

    #[test]
    fn item_markers_can_be_combined_without_changing_business_fields() {
        let marked = op::remove!(op::add!(cat()));

        assert_eq!(marked.id, "cat-1");
        assert_eq!(marked.name, "Miso");
        assert_eq!(marked.image, "cat.jpg");
        assert!(op::adding!(marked));
        assert!(op::removing!(marked));
    }

    #[test]
    fn marked_items_can_be_pushed_without_reassigning_the_collection() {
        let mut cats = DraftField::new(Vec::new());
        cats.add(op::add!(cat()));

        assert!(cats.is_pending());
        assert_eq!(cats.get().len(), 1);
        let item = cats.get().first().unwrap().clone();
        assert!(op::adding!(item));
    }

    #[test]
    fn index_set_insert_keeps_markers_and_replaces_by_identity() {
        let mut cats = DraftField::new(IndexSet::new());
        cats.insert(op::add!(cat()));

        let mut resolved = cat();
        resolved.name = "Juniper".into();
        cats.update_where(resolved, |item| item.id == "cat-1");

        assert_eq!(cats.get().len(), 1);
        assert_eq!(cats.get().first().unwrap().name, "Juniper");
        let item = cats.get().first().unwrap().clone();
        assert!(!op::pending!(item));
    }

    #[test]
    fn index_set_identity_is_only_the_cat_id() {
        let mut cats = DraftField::new(IndexSet::new());
        cats.insert(cat());

        let mut replacement = cat();
        replacement.name = "Juniper".into();
        cats.insert(replacement);

        assert_eq!(cats.get().len(), 1);
        assert_eq!(cats.get().first().unwrap().name, "Juniper");
    }

    #[test]
    fn remove_marks_before_settlement_and_physically_removes_unmarked_items() {
        let mut cats = DraftField::new(Vec::new());
        let item = cat();
        cats.add(item.clone());

        assert!(cats.remove(op::remove!(item.clone())).is_none());
        assert!(cats.is_pending());
        let marked = cats.get().first().unwrap().clone();
        assert!(op::removing!(marked));

        assert!(cats.remove(item).is_some());
        assert!(cats.get().is_empty());
    }
}
