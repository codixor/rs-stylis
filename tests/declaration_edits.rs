use rs_stylis::{
    declaration::DeclarationBlock,
    properties::{Property, PropertyId},
};
use rs_stylis::{
    stylesheet::{ParserOptions, PrinterOptions},
    traits::ToCss,
};

fn property(name: &'static str, value: &'static str) -> Property<'static> {
    Property::parse_string(PropertyId::from(name), value, ParserOptions::default()).unwrap()
}

fn check<'i>(block: &DeclarationBlock<'i>, name: &'i str, value: &'i str, important: bool) {
    let (actual, priority) = block.get(&PropertyId::from(name)).unwrap();
    assert_eq!(priority, important);
    assert_eq!(
        actual.as_ref(),
        &Property::parse_string(PropertyId::from(name), value, ParserOptions::default()).unwrap()
    );
}

#[test]
fn unresolved_partial_edits_are_atomic_but_whole_removal_works() {
    let mut block = DeclarationBlock::parse_string(
        "margin-left:2px;margin:var(--gap)!important",
        ParserOptions::default(),
    )
    .unwrap();
    let before = format!("{block:?}");
    let left = PropertyId::from("margin-left");
    assert!(!block.try_remove(&left));
    block.remove(&left);
    assert!(!block.try_set(property("margin-left", "4px"), false));
    block.set(property("margin-left", "4px"), false);
    assert_eq!(format!("{block:?}"), before);
    assert!(block.try_remove(&PropertyId::from("margin")));
    assert!(block.is_empty());
}

#[test]
fn moving_one_side_between_priorities_preserves_the_other_sides() {
    for (source, priority) in [
        ("margin:1px 2px 3px 4px!important", false),
        ("margin:1px 2px 3px 4px", true),
    ] {
        let mut block = DeclarationBlock::parse_string(source, ParserOptions::default()).unwrap();
        block.set(property("margin-left", "5px"), priority);
        check(&block, "margin-left", "5px", priority);
        check(&block, "margin-top", "1px", !priority);
        check(&block, "margin-right", "2px", !priority);
        check(&block, "margin-bottom", "3px", !priority);
        let css = block.to_css_string(PrinterOptions::default()).unwrap();
        let reparsed = DeclarationBlock::parse_string(&css, ParserOptions::default()).unwrap();
        check(&reparsed, "margin-left", "5px", priority);
        check(&reparsed, "margin-top", "1px", !priority);
        check(&reparsed, "margin-right", "2px", !priority);
        check(&reparsed, "margin-bottom", "3px", !priority);
        assert!(block.try_remove(&PropertyId::from("margin-right")));
        assert!(block.get(&PropertyId::from("margin-right")).is_none());
        check(&block, "margin-top", "1px", !priority);
    }
}

#[test]
fn shorthand_replaces_overlapping_longhands_at_both_priorities() {
    let mut block = DeclarationBlock::parse_string(
        "margin:1px;margin-left:3px;margin-top:5px!important",
        ParserOptions::default(),
    )
    .unwrap();
    block.set(property("margin", "7px"), false);
    check(&block, "margin-left", "7px", false);
    check(&block, "margin-top", "7px", false);
}

#[test]
fn unresolved_normal_shorthand_survives_serialization_after_failed_removal() {
    let mut block =
        DeclarationBlock::parse_string("margin:var(--gap); color:red", ParserOptions::default())
            .unwrap();
    let before = block.to_css_string(PrinterOptions::default()).unwrap();
    assert!(!block.try_remove(&PropertyId::from("margin-left")));
    assert_eq!(
        block.to_css_string(PrinterOptions::default()).unwrap(),
        before
    );
}
