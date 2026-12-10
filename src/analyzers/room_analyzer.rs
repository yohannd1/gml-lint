use crate::json;
use crate::prelude::*;
use std::fs;

pub struct RoomAnalyzer;

impl Analyzer for RoomAnalyzer {
    fn name(&self) -> String {
        String::from("Room Analysis")
    }

    fn analyze(&mut self, state: &ProjectState) -> Result<Vec<String>, String> {
        let contents = fs::read_to_string(&state.project_file).expect("TODO");
        let obj = json::parse(&contents).expect("TODO");

        let rooms: Vec<String> = obj["RoomOrderNodes"]
            .as_array()
            .expect("TODO")
            .iter()
            .map(|r| {
                r["roomId"]["path"]
                    .clone()
                    .as_str()
                    .expect("TODO")
                    .to_owned()
            })
            .collect();

        // TODO: for each room, check if the layers have the specified names and depths as...
        // something. Configure that somewhere in the project.

        Ok(rooms)
    }
}
