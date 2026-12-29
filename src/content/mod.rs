use std::fs;
use std::path::{Path, PathBuf};

use frontmatter::ContentType;

mod frontmatter;
mod section;
mod utils;

pub use section::Section;

#[derive(Debug)]
pub struct Content {
    pub sections: Vec<Section>,
}

impl Content {
    pub fn new(data_dir: &Path) -> Self {
        assert!(
            data_dir.is_dir(),
            "{}: not a directory — run from the repository root",
            data_dir.display()
        );

        let mut paths = markdown_files(data_dir);
        sort_by_prefix(&mut paths);
        tracing::info!(dir = %data_dir.display(), count = paths.len(), "found section files");

        let sections = paths
            .iter()
            .map(|path| {
                let mut section = Section::new(path);
                if section.frontmatter.kind == ContentType::ChildContent {
                    section.load_children(data_dir);
                }
                section
            })
            .collect();

        Self { sections }
    }

    pub fn markdown(&self) -> String {
        let mut buf = String::new();
        for section in &self.sections {
            section.push_markdown(&mut buf);
        }
        finish(buf)
    }

    pub fn html(&self) -> String {
        let options = markdown::Options {
            compile: markdown::CompileOptions {
                // Content is authored in this repo, so raw HTML and non-http protocols
                // (the `tel:` link) are trusted.
                allow_dangerous_html: true,
                allow_dangerous_protocol: true,
                ..markdown::CompileOptions::gfm()
            },
            ..markdown::Options::gfm()
        };
        let source = self.html_source();
        tracing::debug!(source = %source, "section-wrapped markdown");
        markdown::to_html_with_options(&source, &options).expect("markdown to html")
    }

    fn html_source(&self) -> String {
        let mut buf = String::new();
        for section in &self.sections {
            section.push_html(&mut buf);
        }
        finish(buf)
    }
}

fn finish(mut buf: String) -> String {
    let trimmed = buf.trim_end().len();
    buf.truncate(trimmed);
    buf.push('\n');
    buf
}

fn markdown_files(dir: &Path) -> Vec<PathBuf> {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()));
    entries
        .map(|entry| {
            entry
                .unwrap_or_else(|error| panic!("cannot read entry in {}: {error}", dir.display()))
                .path()
        })
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "md"))
        .collect()
}

fn sort_by_prefix(paths: &mut [PathBuf]) {
    paths.sort_by_key(|path| numeric_prefix(path));
}

fn numeric_prefix(path: &Path) -> u32 {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let prefix = name.split_once('-').map_or("", |(prefix, _)| prefix);
    assert!(
        !prefix.is_empty() && prefix.bytes().all(|byte| byte.is_ascii_digit()),
        "{}: expected a numeric `NN-` filename prefix",
        path.display()
    );
    prefix
        .parse()
        .unwrap_or_else(|error| panic!("{}: invalid numeric prefix: {error}", path.display()))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}
