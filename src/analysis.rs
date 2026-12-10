use std::fs;
use std::path::{Path, PathBuf};

pub struct ProjectState {
    pub root: PathBuf,
    pub project_file: PathBuf,
}

pub trait Analyzer {
    fn name(&self) -> String;
    fn analyze(&mut self, state: &ProjectState) -> Result<Vec<String>, String>;
}

impl ProjectState {
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root_str = root.as_ref().as_os_str().to_string_lossy();
        let project_file = get_project_file(&root_str).expect("TODO");

        Self {
            root: PathBuf::from(root.as_ref()),
            project_file,
        }
    }
}

fn get_project_file(root_dir: &str) -> Result<PathBuf, String> {
    let dir_iter =
        fs::read_dir(root_dir).map_err(|e| format!("I/O error in {}: {e}", root_dir))?;

    for entry in dir_iter {
        let entry = entry.map_err(|e| format!("I/O error: {e}"))?;
        let path = entry.path();

        if path.to_string_lossy().ends_with(".yyp") {
            return Ok(path);
        }
    }
    Err("could not find".into())
}
