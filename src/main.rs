mod analysis;
mod analyzers;
mod common;
mod json;
mod prelude;

use crate::prelude::*;
use std::io;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let root_dir = &args[1];
    println!("Project path: {root_dir:?}");

    let ps = ProjectState::new(root_dir);
    let mut analyzers = analyzers::all();

    for an in analyzers.iter_mut() {
        println!("=== {} ===", an.name());
        match an.analyze(&ps) {
            Ok(o) => for x in &o {
                println!("  {x}");
            }
            Err(e) => println!("  Failure analyzing: {e}"),
        }
        println!();
    }

    Ok(())
}
