mod code_analyzer;
mod room_analyzer;
mod common;

use crate::prelude::*;
pub use code_analyzer::*;
pub use room_analyzer::*;

pub fn all() -> Vec<Box<dyn Analyzer>> {
    vec![Box::new(RoomAnalyzer), Box::new(CodeAnalyzer)]
}
