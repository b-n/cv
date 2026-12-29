use std::fs;
use std::path::Path;

// File in `public/` holding the page template; it is not copied verbatim.
pub const TEMPLATE_FILE: &str = "index.html";

pub fn recreate_dir(dir: &Path) {
    if dir.exists() {
        fs::remove_dir_all(dir)
            .unwrap_or_else(|error| panic!("cannot remove {}: {error}", dir.display()));
    }
    fs::create_dir_all(dir)
        .unwrap_or_else(|error| panic!("cannot create {}: {error}", dir.display()));
    tracing::info!(dir = %dir.display(), "recreated build directory");
}

pub fn write_file(path: &Path, content: &str) {
    fs::write(path, content)
        .unwrap_or_else(|error| panic!("cannot write {}: {error}", path.display()));
    tracing::info!(path = %path.display(), bytes = content.len(), "wrote file");
}

pub fn copy_public(public_dir: &Path, build_dir: &Path) {
    assert!(
        public_dir.is_dir(),
        "{}: missing static asset directory",
        public_dir.display()
    );
    let template = public_dir.join(TEMPLATE_FILE);
    for entry in read_dir(public_dir) {
        let source = entry.path();
        if source == template {
            continue;
        }
        copy_entry(&source, &build_dir.join(entry.file_name()));
    }
}

fn copy_entry(source: &Path, target: &Path) {
    if source.is_dir() {
        fs::create_dir_all(target)
            .unwrap_or_else(|error| panic!("cannot create {}: {error}", target.display()));
        for entry in read_dir(source) {
            copy_entry(&entry.path(), &target.join(entry.file_name()));
        }
    } else {
        fs::copy(source, target).unwrap_or_else(|error| {
            panic!(
                "cannot copy {} to {}: {error}",
                source.display(),
                target.display()
            )
        });
        tracing::info!(from = %source.display(), to = %target.display(), "copied static asset");
    }
}

fn read_dir(dir: &Path) -> Vec<fs::DirEntry> {
    fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()))
        .map(|entry| {
            entry.unwrap_or_else(|error| panic!("cannot read entry in {}: {error}", dir.display()))
        })
        .collect()
}
