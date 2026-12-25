use crate::prelude::*;

pub struct CodeAnalyzer;

impl Analyzer for CodeAnalyzer {
    fn name(&self) -> String {
        String::from("Code Analysis")
    }

    fn analyze(&mut self, _state: &ProjectState) -> Result<Vec<String>, String> {
        Ok(vec![format!("...")])
    }
}
