use crate::json;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Iterator for walking through all files in a directory, recursively.
pub struct FileIterDfs<'a> {
    root: &'a Path,
    is_start: bool,
    stack: Vec<PathBuf>,
}

impl<'a> FileIterDfs<'a> {
    pub fn new(root: &'a Path) -> Self {
        Self {
            root,
            is_start: true,
            stack: vec![],
        }
    }

    pub fn root(&self) -> &'a Path {
        self.root
    }

    fn read_dir(&mut self, dir: impl AsRef<Path> + std::fmt::Debug) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            self.stack.push(entry?.path());
        }

        Ok(())
    }
}

impl Iterator for FileIterDfs<'_> {
    type Item = PathBuf;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_start {
            self.read_dir(self.root).expect("TODO");
            self.is_start = false;
        }

        while let Some(p) = self.stack.pop() {
            if p.is_dir() {
                self.read_dir(p).expect("TODO");
            } else {
                return Some(p);
            }
        }

        None
    }
}

fn find_all_with_ext(root_dir: &str, ext: &str) -> Vec<PathBuf> {
    let suff = format!(".{ext}");
    FileIterDfs::new(Path::new(root_dir))
        .filter(|p| p.to_string_lossy().ends_with(&suff))
        .collect()
}

fn find_all_scripts(root_dir: &str) -> Result<Vec<PathBuf>, String> {
    let ret = find_all_with_ext(root_dir, "yy")
        .into_iter()
        .filter(|p| is_script_file(p))
        .map(|mut p| {
            let stem = p.file_stem().expect("TODO").to_string_lossy().to_string();
            p.pop();
            p.push(format!("{}.gml", stem));
            p
        })
        .collect();

    Ok(ret)
}

fn is_script_file(path: &Path) -> bool {
    let contents = fs::read_to_string(path).expect("TODO");
    let obj = json::parse(&contents).expect("TODO");
    !obj["$GMScript"].is_null()
}
