use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

// Placeholders in the template filled by `set_content` / `set_additional_head`.
const CONTENT_PLACEHOLDER: &str = "{{generated}}";
const HEAD_PLACEHOLDER: &str = "{{additional_head}}";

#[derive(Debug)]
pub struct Template {
    source: PathBuf,
    buffer: String,
}

impl Template {
    pub fn new(path: &Path, mut buffer: String) -> Self {
        let mut file = File::open(path)
            .unwrap_or_else(|error| panic!("cannot open {}: {error}", path.display()));
        file.read_to_string(&mut buffer)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        Self {
            source: path.to_path_buf(),
            buffer,
        }
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "caller hands over ownership so the value cannot be reused"
    )]
    pub fn set_content(&mut self, content: String) {
        assert!(
            self.buffer.contains(CONTENT_PLACEHOLDER),
            "{}: missing `{CONTENT_PLACEHOLDER}` placeholder",
            self.source.display()
        );
        self.buffer = self.buffer.replace(CONTENT_PLACEHOLDER, &content);
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "caller hands over ownership so the value cannot be reused"
    )]
    pub fn set_additional_head(&mut self, head: String) {
        assert!(
            self.buffer.contains(HEAD_PLACEHOLDER),
            "{}: missing `{HEAD_PLACEHOLDER}` placeholder",
            self.source.display()
        );
        self.buffer = self.buffer.replace(HEAD_PLACEHOLDER, &head);
    }

    pub fn content(self) -> String {
        self.buffer
    }
}
