use std::path::{Path, PathBuf};

use super::frontmatter::{self, ChildOrder, Frontmatter};

use super::utils::strip_tags;
use super::{markdown_files, read, sort_by_prefix};

#[derive(Debug)]
pub struct Section {
    pub source: PathBuf,
    pub frontmatter: Frontmatter,
    pub body: String,
    pub children: Vec<Section>,
}

impl Section {
    pub fn new(path: &Path) -> Self {
        let source = read(path);
        tracing::debug!(path = %path.display(), source = %source, "read markdown source");
        let parsed = frontmatter::parse(&source, path);
        Self {
            source: path.to_path_buf(),
            frontmatter: parsed.frontmatter,
            body: parsed.body,
            children: Vec::new(),
        }
    }

    pub fn load_children(&mut self, data_dir: &Path) {
        let subdir = self.frontmatter.path.as_ref().unwrap_or_else(|| {
            panic!(
                "{}: `child_content` requires `path` in frontmatter",
                self.source.display()
            )
        });
        let dir = data_dir.join(subdir);
        assert!(
            dir.is_dir(),
            "{}: child directory {} does not exist",
            self.source.display(),
            dir.display()
        );

        let mut paths = markdown_files(&dir);
        sort_by_prefix(&mut paths);
        if self.frontmatter.child_order == Some(ChildOrder::Desc) {
            paths.reverse();
        }
        tracing::info!(dir = %dir.display(), count = paths.len(), order = ?self.frontmatter.child_order, "found child files");

        self.children = paths.iter().map(|path| Section::new(path)).collect();
    }

    pub fn push_markdown(&self, buf: &mut String) {
        push_block(buf, &strip_tags(&self.body, &self.source));
        for child in &self.children {
            child.push_markdown(buf);
        }
    }

    pub fn push_html(&self, buf: &mut String) {
        let mut inner = String::new();
        push_block(&mut inner, &self.body);
        for child in &self.children {
            child.push_html(&mut inner);
        }
        push_block(buf, &wrap_section(&self.frontmatter.id, &inner));
    }
}

fn wrap_section(id: &str, content: &str) -> String {
    let class = format!("section-{id}");
    let content = content.trim();
    if content.is_empty() {
        return format!("<section class=\"{class}\">\n\n</section>");
    }
    format!("<section class=\"{class}\">\n\n{content}\n\n</section>")
}

fn push_block(buf: &mut String, text: &str) {
    if text.is_empty() {
        return;
    }
    buf.push_str(text);
    buf.push_str("\n\n");
}
