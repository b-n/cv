mod content;
mod styles;
mod template;
mod util;

use content::Content;
use styles::section_styles;
use template::Template;
use tracing_subscriber::EnvFilter;
use util::{TEMPLATE_FILE, copy_public, recreate_dir, write_file};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    let root = std::env::current_dir().expect("cannot resolve current directory");
    let data_dir = root.join("data");
    let public_dir = root.join("public");
    let build_dir = root.join("build");

    tracing::info!(root = %root.display(), "building CV");

    let content = Content::new(&data_dir);
    let markdown = content.markdown();
    tracing::debug!(markdown = %markdown, "Generated Markdown");

    let html = content.html();
    tracing::debug!(html = %html, "Rendered html");
    let head_styles = section_styles(&content.sections);
    tracing::debug!(styles = %head_styles, "generated section styles");

    let mut template = Template::new(&public_dir.join(TEMPLATE_FILE), String::new());
    template.set_content(html);
    template.set_additional_head(head_styles);
    let page = template.content();
    tracing::debug!(page = %page, "injected into template");

    recreate_dir(&build_dir);
    write_file(&build_dir.join("index.md"), &markdown);
    write_file(&build_dir.join("index.html"), &page);
    copy_public(&public_dir, &build_dir);

    tracing::info!(build_dir = %build_dir.display(), "build complete");
}
