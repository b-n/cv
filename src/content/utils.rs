//! Markdown helpers for the content pipeline.

use std::path::Path;

use markdown::mdast::Node;

/// Drops raw HTML from markdown so `index.md` keeps the text but not the markup.
///
/// The parser locates the HTML nodes, so tags inside code spans, autolinks and
/// prose are left alone; only the HTML nodes themselves are converted to text,
/// keeping any text they wrap (e.g. the tenure lines). An HTML block containing
/// `only-print` is dropped entirely, as it is print-only; keep it free of blank
/// lines so it stays a single node.
///
/// # Panics
///
/// Panics if `source` cannot be parsed as markdown or an HTML node cannot be
/// rendered to text.
pub fn strip_tags(source: &str, path: &Path) -> String {
    let tree = markdown::to_mdast(source, &markdown::ParseOptions::gfm())
        .unwrap_or_else(|error| panic!("{}: cannot parse markdown: {error}", path.display()));
    let mut edits = Vec::new();
    collect_html(&tree, &mut edits);
    let mut out = String::with_capacity(source.len());
    let mut cursor = 0;
    for (start, end, replacement) in edits {
        out.push_str(&source[cursor..start]);
        out.push_str(&replacement);
        cursor = end;
    }
    out.push_str(&source[cursor..]);
    out
}

fn collect_html(node: &Node, edits: &mut Vec<(usize, usize, String)>) {
    if let Node::Html(html) = node {
        if let Some(position) = node.position() {
            let replacement = if html.value.contains("only-print") {
                String::new()
            } else {
                strip_html_tags(&html.value)
            };
            edits.push((position.start.offset, position.end.offset, replacement));
        }
        return;
    }
    if let Some(children) = node.children() {
        for child in children {
            collect_html(child, edits);
        }
    }
}

fn strip_html_tags(fragment: &str) -> String {
    // Wide enough that the fragments never wrap.
    const WIDTH: usize = 1_000_000;
    html2text::config::plain_no_decorate()
        .string_from_read(fragment.as_bytes(), WIDTH)
        .unwrap_or_else(|error| panic!("cannot strip HTML from {fragment:?}: {error}"))
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::strip_tags;

    fn strip(source: &str) -> String {
        strip_tags(source, Path::new("test.md"))
    }

    #[test]
    fn drops_html_flow_and_keeps_markdown() {
        let out = strip("<div class=\"no-print\">\n\nI am:\n\n- item\n\n</div>");
        assert!(!out.contains('<'), "{out}");
        assert!(out.contains("- item"), "{out}");
    }

    #[test]
    fn drops_inline_html_and_keeps_text() {
        let out = strip(
            "<div class=\"tenure\">Amsterdam</div>\n\n<a rel=\"me\" href=\"https://x\">Mastodon</a>",
        );
        assert!(!out.contains('<'), "{out}");
        assert!(out.contains("Amsterdam"), "{out}");
        assert!(out.contains("Mastodon"), "{out}");
    }

    #[test]
    fn drops_only_print_content() {
        let out = strip("keep\n\n<div class=\"only-print\">\nsecret\n</div>\n\nafter");
        assert!(!out.contains("secret"), "{out}");
        assert!(out.contains("keep"), "{out}");
        assert!(out.contains("after"), "{out}");
    }
}
