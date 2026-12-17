use liminal::Store;

#[liminal::item]
#[derive(Clone, PartialEq)]
pub struct Cat {
    pub id: String,
    pub name: String,
    pub image: String,
}

#[derive(Clone, PartialEq, Store)]
pub struct Model {
    pub cats: Vec<Cat>,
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
        Cat::new("cat-1".into(), "Miso".into(), "cat.jpg".into())
    }

    #[test]
    fn item_markers_are_hidden_from_the_model_shape() {
        let pending = op::set::pending!(cat());
        let adding = op::set::adding!(cat());
        let removing = op::set::removing!(cat());

        assert!(op::is::pending!(pending));
        assert!(op::is::adding!(adding));
        assert!(op::is::removing!(removing));
        assert!(!op::is::pending!(cat()));
    }

    #[test]
    fn item_markers_can_be_combined_without_changing_business_fields() {
        let marked = op::set::removing!(op::set::adding!(cat()));

        assert_eq!(marked.id, "cat-1");
        assert_eq!(marked.name, "Miso");
        assert_eq!(marked.image, "cat.jpg");
        assert!(op::is::adding!(marked));
        assert!(op::is::removing!(marked));
    }

    #[test]
    fn marked_items_can_be_pushed_without_reassigning_the_collection() {
        let mut cats = DraftField::new(Vec::new());
        cats.add(op::set::adding!(cat()));

        assert!(cats.is_pending());
        assert_eq!(cats.get().len(), 1);
        let item = cats.get().first().unwrap().clone();
        assert!(op::is::adding!(item));
    }

    #[test]
    fn remove_marks_before_settlement_and_physically_removes_unmarked_items() {
        let mut cats = DraftField::new(Vec::new());
        let item = cat();
        cats.add(item.clone());

        assert!(cats.remove(op::set::removing!(item.clone())).is_none());
        assert!(cats.is_pending());
        let marked = cats.get().first().unwrap().clone();
        assert!(op::is::removing!(marked));

        assert!(cats.remove(item).is_some());
        assert!(cats.get().is_empty());
    }
}
