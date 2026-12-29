use std::path::Path;

use gray_matter::{engine::YAML, Matter};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    Section,
    ChildContent,
}

#[derive(Debug, Deserialize)]
pub struct Frontmatter {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ContentType,
    pub path: Option<String>,
    pub child_order: Option<ChildOrder>,
    pub color: Option<String>,
    pub background_color: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChildOrder {
    Asc,
    Desc,
}

#[derive(Debug)]
pub struct Parsed {
    pub frontmatter: Frontmatter,
    pub body: String,
}

pub fn parse(source: &str, path: &Path) -> Parsed {
    let matter = Matter::<YAML>::new();
    let entity = matter
        .parse::<Frontmatter>(source)
        .unwrap_or_else(|error| panic!("{}: invalid frontmatter: {error}", path.display()));
    let frontmatter = entity
        .data
        .unwrap_or_else(|| panic!("{}: missing frontmatter", path.display()));
    if let Some(color) = &frontmatter.color {
        validate_color(color, "color", path);
    }
    if let Some(background_color) = &frontmatter.background_color {
        validate_color(background_color, "background_color", path);
    }
    Parsed {
        frontmatter,
        body: entity.content.trim().to_owned(),
    }
}

fn validate_color(value: &str, field: &str, path: &Path) {
    let valid = value.strip_prefix('#').is_some_and(|hex| {
        matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    assert!(
        valid,
        "{}: invalid `{field}` colour `{value}` — expected #rgb, #rgba, #rrggbb or #rrggbbaa",
        path.display()
    );
}
