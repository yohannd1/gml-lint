use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    {fs, io},
};

mod json_fix;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let root_dir = &args[1];
    eprintln!("Path: {root_dir:?}");

    let an = Analyzer::new(root_dir);

    let contents = fs::read_to_string(&an.project_file).expect("TODO");
    let obj = parse_json_lenient(&contents).expect("TODO");

    let rooms: Vec<String> = obj["RoomOrderNodes"]
        .as_array()
        .expect("TODO")
        .iter()
        .map(|r| r["roomId"]["path"].clone().as_str().expect("TODO").to_owned())
        .collect();

    eprintln!("{rooms:?}");

    // for scr in find_all_scripts(root_dir).expect("TODO") {
    //     eprintln!("{}", scr.display());
    // }

    Ok(())
}

fn parse_json_lenient(s: &str) -> serde_json::Result<Value> {
    let fixed_json = json_fix::fix(s);
    serde_json::from_str(&fixed_json)
}

fn get_project_file(root_dir: &str) -> Result<PathBuf, String> {
    let dir_iter =
        fs::read_dir(&root_dir).map_err(|e| format!("I/O error in {}: {e}", root_dir))?;

    for entry in dir_iter {
        let entry = entry.map_err(|e| format!("I/O error: {e}"))?;
        let path = entry.path();

        if path.to_string_lossy().ends_with(".yyp") {
            return Ok(path);
        }
    }
    Err("could not find".into())
}

fn find_all_with_ext(root_dir: &str, ext: &str) -> Result<Vec<PathBuf>, String> {
    let mut st = vec![PathBuf::from(root_dir)];
    let mut ret = Vec::new();

    let suff = format!(".{ext}");
    let suff = &suff;

    while !st.is_empty() {
        let p = st.pop().unwrap();

        let dir_iter =
            fs::read_dir(&p).map_err(|e| format!("I/O error in {}: {e}", p.display()))?;

        for entry in dir_iter {
            let entry = entry.map_err(|e| format!("I/O error: {e}"))?;
            let path = entry.path();

            if path.is_dir() {
                st.push(path);
            } else if path.to_string_lossy().ends_with(suff) {
                ret.push(path);
            }
        }
    }

    Ok(ret)
}

fn find_all_scripts(root_dir: &str) -> Result<Vec<PathBuf>, String> {
    let ret = find_all_with_ext(root_dir, "yy")?
        .into_iter()
        .filter(|p| is_script_file(&p))
        .map(|mut p| {
            let stem = p.file_stem().expect("TODO").to_string_lossy().to_string();
            p.pop();
            p.push(&format!("{}.gml", stem));
            p
        })
        .collect();

    Ok(ret)
}

fn is_script_file(path: &Path) -> bool {
    let contents = fs::read_to_string(path).expect("TODO");
    let obj = parse_json_lenient(&contents).expect("TODO");
    !obj["$GMScript"].is_null()
}

struct Analyzer {
    root: PathBuf,
    project_file: PathBuf,
}

impl Analyzer {
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root_str = root.as_ref().as_os_str().to_string_lossy();
        let project_file = get_project_file(&root_str).expect("TODO");

        Self {
            root: PathBuf::from(root.as_ref()),
            project_file,
        }
    }
}

