use rs_stylis::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet, Targets};

pub fn minify_for_targets(css: &str, targets: Targets) -> String {
    let mut sheet = StyleSheet::parse(css, ParserOptions::default()).unwrap();
    sheet
        .minify(MinifyOptions {
            targets,
            ..MinifyOptions::default()
        })
        .unwrap();
    sheet
        .to_css(PrinterOptions {
            minify: true,
            targets,
            ..PrinterOptions::default()
        })
        .unwrap()
        .code
        .trim_end()
        .to_owned()
}
