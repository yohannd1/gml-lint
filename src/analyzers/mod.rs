mod room_analyzer;

use crate::prelude::*;
pub use room_analyzer::*;

pub fn all() -> Vec<Box<dyn Analyzer>> {
    vec![Box::new(RoomAnalyzer)]
}
