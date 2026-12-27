use crate::prelude::*;
mod parser;

pub struct CodeAnalyzer;

impl Analyzer for CodeAnalyzer {
    fn name(&self) -> String {
        String::from("Code Analysis")
    }

    fn analyze(&mut self, state: &ProjectState) -> Result<Vec<String>, String> {
        let mut v = vec![
            "...".to_owned(),
        ];

        Ok(v)
    }
}
