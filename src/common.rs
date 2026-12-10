use std::{
    path::{Path, PathBuf},
    fs,
};
use crate::json;

fn find_all_with_ext(root_dir: &str, ext: &str) -> Result<Vec<PathBuf>, String> {
    let mut st = vec![PathBuf::from(root_dir)];
    let mut ret = Vec::new();

    let suff = format!(".{ext}");
    let suff = &suff;

    while let Some(p) = st.pop() {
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
