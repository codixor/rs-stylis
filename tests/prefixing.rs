use pretty_assertions::assert_eq;
use rs_stylis::{Browsers, Features, Targets};

mod support;
use support::minify_for_targets;

#[test]
fn emits_prefix_lowering_output_from_golden() {
    let targets = Targets {
        include: Features::VendorPrefixes,
        ..Targets::default()
    };

    let output = minify_for_targets(
        ".field{appearance:none;user-select:none;backdrop-filter:blur(4px)}",
        targets,
    );

    assert_eq!(
        output,
        include_str!("golden/prefix_lowering_minified.css").trim()
    );
}

#[test]
fn transition_prefixes_follow_the_union_of_browser_targets() {
    let legacy = Browsers {
        safari: Some(5 << 16),
        firefox: Some(14 << 16),
        ..Browsers::default()
    };
    let modern = Browsers {
        chrome: Some(120 << 16),
        ..Browsers::default()
    };
    let css = ".notice{transition:opacity 1s!important}";
    let prefixed = concat!(
        ".notice{-webkit-transition:opacity 1s!important;",
        "-moz-transition:opacity 1s!important;transition:opacity 1s!important}"
    );
    assert_eq!(minify_for_targets(css, legacy.into()), prefixed);
    assert_eq!(minify_for_targets(prefixed, legacy.into()), prefixed);
    assert_eq!(minify_for_targets(prefixed, modern.into()), css);
}

#[test]
fn disabling_generated_prefixes_overrides_a_legacy_target() {
    let browsers = Browsers {
        ie: Some(11 << 16),
        ..Browsers::default()
    };
    let css = ".label{user-select:none}";
    assert_eq!(
        minify_for_targets(css, browsers.into()),
        ".label{-ms-user-select:none;user-select:none}"
    );
    let targets = Targets {
        exclude: Features::VendorPrefixes,
        ..browsers.into()
    };
    assert_eq!(minify_for_targets(css, targets), css);
}

#[test]
fn placeholder_prefix_is_emitted_as_a_separate_selector_rule() {
    let css = "input::placeholder{opacity:1}";
    let old = Browsers {
        chrome: Some(50 << 16),
        ..Browsers::default()
    };
    let modern = Browsers {
        chrome: Some(120 << 16),
        ..Browsers::default()
    };
    assert_eq!(
        minify_for_targets(css, old.into()),
        "input::-webkit-input-placeholder{opacity:1}input::placeholder{opacity:1}"
    );
    assert_eq!(minify_for_targets(css, modern.into()), css);
}

#[test]
fn keyframes_get_a_prefixed_copy_with_the_same_name_and_frames() {
    let css = "@keyframes blink{0%{opacity:0}to{opacity:1}}";
    let old = Browsers {
        safari: Some(6 << 16),
        ..Browsers::default()
    };
    let modern = Browsers {
        safari: Some(17 << 16),
        ..Browsers::default()
    };
    assert_eq!(
        minify_for_targets(css, old.into()),
        format!("@-webkit-keyframes blink{{0%{{opacity:0}}to{{opacity:1}}}}{css}")
    );
    assert_eq!(minify_for_targets(css, modern.into()), css);
}
