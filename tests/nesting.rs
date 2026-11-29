use pretty_assertions::assert_eq;
use rs_stylis::{Features, Targets};

mod support;
use support::minify_for_targets;

fn flatten() -> Targets {
    Targets {
        include: Features::Nesting,
        ..Targets::default()
    }
}

#[test]
fn parent_list_specificity_is_preserved_at_each_ampersand() {
    let input = ".notice, #app { & + & { opacity: 1 } }";
    assert_eq!(
        minify_for_targets(input, flatten()),
        ":is(.notice,#app)+:is(.notice,#app){opacity:1}"
    );
}

#[test]
fn implicit_descendants_and_relative_combinators_keep_their_ancestors() {
    let input = ".panel { .row { > .cell { + .badge { z-index: 2 } } } }";
    assert_eq!(
        minify_for_targets(input, flatten()),
        ".panel .row>.cell+.badge{z-index:2}"
    );
}

#[test]
fn lowering_preserves_declarations_after_a_nested_rule() {
    // Both selectors have equal specificity on a focused .tab.
    let input = ".tab { opacity: 0; &:where(:focus) { opacity: 1 } opacity: .5 }";
    let flattened = ".tab{opacity:0}.tab:where(:focus){opacity:1}.tab{opacity:0.5}";
    assert_eq!(minify_for_targets(input, flatten()), flattened);
    let native = minify_for_targets(input, Targets::default());
    assert!(native.contains("&:where(:focus)"), "{native}");
    assert_eq!(minify_for_targets(&native, flatten()), flattened);
}

#[test]
fn nested_media_keeps_both_parent_declarations_and_descendants_scoped() {
    let input =
        ".card { @media print { opacity: .5; &:hover { opacity: 1 } } } .after { z-index: 1 }";
    assert_eq!(
        minify_for_targets(input, flatten()),
        "@media print{.card{opacity:0.5}.card:hover{opacity:1}}.after{z-index:1}"
    );
}
