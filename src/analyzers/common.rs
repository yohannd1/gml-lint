use crate::json::{self, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub enum Kind {
    Object,
    Script,
    Other,
}

pub struct Resource {
    name: String,
    path: PathBuf,
    kind: Kind,
}

pub fn get_resources(project_file: &str) -> Result<Vec<Resource>, String> {
    let contents = fs::read_to_string(project_file).expect("TODO");
    let obj = json::parse(&contents).expect("TODO");

    let parse_resource = |e: &Value| -> Result<Resource, String> {
        let data = &e["id"];
        let name = data["name"].as_str().expect("TODO").to_owned();
        let rel_path = data["path"].as_str().expect("TODO").to_owned();
        let path = path_to_resource(project_file, &rel_path);
        let kind = get_resource_kind(&path)?;
        Ok(Resource { name, path, kind })
    };

    let resources = obj["resources"].as_array().expect("TODO");
    resources.into_iter().map(parse_resource).collect()
}

fn basename(mut p: PathBuf) -> PathBuf {
    _ = p.pop();
    p
}

fn path_to_resource(project_file: &str, rel_path: &str) -> PathBuf {
    let mut buf = PathBuf::from(project_file);
    buf = basename(buf);
    buf.extend(Path::new(rel_path));
    buf
}

fn get_resource_kind(path: &impl AsRef<Path>) -> Result<Kind, String> {
    let contents = fs::read_to_string(path).expect("TODO");
    let obj = json::parse(&contents).expect("TODO");

    if !obj["$GMObject"].is_null() {
        Ok(Kind::Object)
    } else if !obj["$GMScript"].is_null() {
        Ok(Kind::Script)
    } else {
        Err("unknown resource type".into())
    }
}
