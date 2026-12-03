use std::sync::{Arc, RwLock};

use pretty_assertions::assert_eq;
use rs_stylis::error::ParserError;
use rs_stylis::properties::PropertyId;
use rs_stylis::rules::CssRule;
use rs_stylis::traits::Parse;
use rs_stylis::values::string::CSSString;
use rs_stylis::{ParserOptions, PrinterOptions, StyleSheet};

#[test]
fn derived_parser_accepts_the_cssparser_cursor_and_retains_bad_keywords() {
    use rs_stylis::properties::{custom::Token, position::ZIndex, svg::ColorRendering};

    let mut input = cssparser::Parser::new("auto 7 unknown");
    assert_eq!(ZIndex::parse(&mut input).unwrap(), ZIndex::Auto);
    assert_eq!(ZIndex::parse(&mut input).unwrap(), ZIndex::Integer(7));
    let error = ColorRendering::parse(&mut input).unwrap_err();
    assert!(matches!(
        error.kind,
        cssparser::ParseErrorKind::Custom(ParserError::UnexpectedToken(Token::Ident(name)))
            if name.as_ref() == "unknown"
    ));
}

#[test]
fn inline_error_points_to_the_bad_declaration() {
    let Err(error) = rs_stylis::StyleAttribute::parse(
        "color: red;\n  width 4px; height: 2px",
        ParserOptions {
            filename: "inline.css".into(),
            ..ParserOptions::default()
        },
    ) else {
        panic!("expected the missing colon to be rejected");
    };
    let loc = error.loc.unwrap();
    assert_eq!(loc.filename, "inline.css");
    assert_eq!((loc.line, loc.column), (1, 3));
}

#[test]
fn strings_and_comments_do_not_terminate_a_declaration() {
    let css =
        r#".label { content: "a;}\22 b"; /* ;} */ width: 3px!important } .next { height: 1px }"#;
    let sheet = StyleSheet::parse(css, ParserOptions::default()).unwrap();
    let [CssRule::Style(label), CssRule::Style(_)] = sheet.rules.0.as_slice() else {
        panic!("expected two style rules");
    };
    let (content, important) = label
        .declarations
        .get(&PropertyId::from("content"))
        .unwrap();
    assert!(!important);
    let value = content
        .value_to_css_string(PrinterOptions::default())
        .unwrap();
    assert_eq!(CSSString::parse_string(&value).unwrap().as_ref(), "a;}\"b");
    let (width, important) = label.declarations.get(&PropertyId::Width).unwrap();
    assert!(important);
    assert_eq!(
        width
            .value_to_css_string(PrinterOptions::default())
            .unwrap(),
        "3px"
    );
}

#[test]
fn import_and_namespace_must_precede_style_rules() {
    let valid =
        "@layer base; @import 'theme.css'; @namespace svg 'urn:svg'; svg|path { opacity: 1 }";
    let sheet = StyleSheet::parse(valid, ParserOptions::default()).unwrap();
    assert!(matches!(
        sheet.rules.0.as_slice(),
        [
            CssRule::LayerStatement(_),
            CssRule::Import(_),
            CssRule::Namespace(_),
            CssRule::Style(_)
        ]
    ));
    for (late_rule, expected) in [
        ("@import 'theme.css';", ParserError::UnexpectedImportRule),
        (
            "@namespace svg 'urn:svg';",
            ParserError::UnexpectedNamespaceRule,
        ),
    ] {
        let css = format!(".first {{ opacity: 1 }}\n{late_rule}");
        let err = StyleSheet::parse(
            &css,
            ParserOptions {
                filename: "order.css".into(),
                ..ParserOptions::default()
            },
        )
        .unwrap_err();
        assert_eq!(err.kind, expected);
        let loc = err.loc.unwrap();
        assert_eq!(loc.filename, "order.css");
        assert_eq!(loc.line, 1);
    }
}

#[test]
fn recovery_skips_each_bad_rule_and_preserves_neighboring_declarations() {
    let input = ".box { width: 1px;\n@font-face {} height: 2px!important;\n@keyframes x {} opacity: 1 }\n.after { z-index: 3 }";
    let strict = StyleSheet::parse(
        input,
        ParserOptions {
            filename: "recover.css".into(),
            ..ParserOptions::default()
        },
    )
    .unwrap_err();
    let warnings = Arc::new(RwLock::new(Vec::new()));
    let sheet = StyleSheet::parse(
        input,
        ParserOptions {
            filename: "recover.css".into(),
            error_recovery: true,
            warnings: Some(Arc::clone(&warnings)),
            ..ParserOptions::default()
        },
    )
    .unwrap();
    let warnings = warnings.read().unwrap();
    assert_eq!(warnings.len(), 2);
    assert_eq!(warnings[0], strict);
    assert_eq!(strict.loc.as_ref().unwrap().line, 1);
    assert!(
        matches!(strict.kind, ParserError::AtRuleInvalid(ref name) if name.as_ref() == "font-face")
    );
    assert_eq!(warnings[1].loc.as_ref().unwrap().line, 2);
    let css = sheet
        .to_css(PrinterOptions {
            minify: true,
            ..PrinterOptions::default()
        })
        .unwrap()
        .code;
    assert_eq!(
        css.trim_end(),
        ".box{width:1px;opacity:1;height:2px!important}.after{z-index:3}"
    );
}

#[test]
fn invalid_priority_after_a_nested_rule_does_not_replace_valid_declarations() {
    let css = ".box { width: 1px; & .child { height: 2px } width: 3px!important; width: 4px!bogus; opacity: 1 }";
    let warnings = Arc::new(RwLock::new(Vec::new()));
    let sheet = StyleSheet::parse(
        css,
        ParserOptions {
            error_recovery: true,
            warnings: Some(Arc::clone(&warnings)),
            ..ParserOptions::default()
        },
    )
    .unwrap();
    assert_eq!(warnings.read().unwrap().len(), 1);
    let output = sheet
        .to_css(PrinterOptions {
            minify: true,
            targets: rs_stylis::Targets {
                include: rs_stylis::Features::Nesting,
                ..Default::default()
            },
            ..PrinterOptions::default()
        })
        .unwrap();
    assert_eq!(
        output.code.trim_end(),
        ".box{width:1px}.box .child{height:2px}.box{opacity:1;width:3px!important}"
    );
}
