use crate::json;

pub enum Kind {
    Object,
    Script,
    Other,
}

pub struct Resource {
    name: String,
    kind: Kind,
}

pub fn get_resources(project_file: &str) -> Result<Vec<Resource>, String> {
    let contents = fs::read_to_string(project_file).expect("TODO");
    let obj = json::parse(&contents).expect("TODO");

    let resources = obj["resources"].as_array().expect("TODO");
    resources
        .into_iter()
        .map(|e| {
            let data = e["id"];
            let name = data["name"].as_str().expect("TODO").to_owned();
            let rel_path = data["path"].as_str().expect("TODO").to_owned();
            let path = path_to_resource(project_file, &rel_path);
            let kind = get_resource_kind(&path)?;
            Ok(Resource { name, kind })
        })
        .collect()
}

fn path_to_resource(project_file: &str, rel_path: &str) -> PathBuf {
    let mut buf = PathBuf::from(project_file);
    _ = buf.pop();
    buf.extend(Path::from(rel_path));
    buf
}

fn get_resource_kind(path: &str) -> Result<Kind, String> {
    let contents = fs::read_to_string(path).expect("TODO");
    let obj = json::parse(&contents).expect("TODO");

    if !obj["$GMObject"].is_null() {
        Kind::Object
    } else if !obj["$GMScript"].is_null() {
        Kind::Object
    } else {
        Err("unknown resource type".into())
    }
}
