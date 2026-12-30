use surface::{ViewModel, model, views};

model! {
  pub struct Shelf {
    pub name: String,
  }
}

mod letters {
  surface::model! {
    pub struct Receipt {
      pub total: i64,
    }
  }
}

views! {
  fn all;
  Shelf => "shelf",
  use Shelf => "shelf-row" shared,
  letters::Receipt => "receipt" letter,
}

#[test]
fn views_lists_each_view_and_gives_a_model_its_first() {
  let pages = all();
  let pages: Vec<_> = pages.iter().map(|p| (p.name.as_ref(), p.shared, p.letter)).collect();
  assert_eq!(pages, [("shelf", false, false), ("shelf-row", true, false), ("receipt", false, true)]);
  assert_eq!((Shelf::VIEW, letters::Receipt::VIEW), ("shelf", "receipt"));
}
