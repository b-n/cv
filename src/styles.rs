use std::fmt::Write as _;

use crate::content::Section;

pub fn section_styles(sections: &[Section]) -> String {
    let rules: String = sections.iter().filter_map(generate_rule).collect();
    format!("<style>\n      /* Generated from `data/` frontmatter. */\n{rules}    </style>")
}

fn generate_rule(section: &Section) -> Option<String> {
    let frontmatter = &section.frontmatter;
    let mut declarations = String::new();
    for (name, value) in [
        ("--section-color", &frontmatter.color),
        ("--section-background-color", &frontmatter.background_color),
    ] {
        if let Some(value) = value {
            let _ = writeln!(declarations, "        {name}: {value};");
        }
    }
    if declarations.is_empty() {
        return None;
    }
    Some(format!(
        "      .section-{} {{\n{declarations}      }}\n",
        frontmatter.id
    ))
}
