//! Writes each Rust sample of the README into a function, or into a module if it has its own `main`.

use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

const README: &str = "../../README.md";

fn main() {
    println!("cargo:rerun-if-changed={README}");
    let readme = fs::read_to_string(README).expect("the README exists");
    let mut code = String::new();
    let mut lines = readme.lines().zip(1..);
    while let Some((line, number)) = lines.next() {
        if line != "```rust" {
            continue;
        }
        let sample: Vec<&str> = lines
            .by_ref()
            .map(|(line, _)| line)
            .take_while(|line| *line != "```")
            .collect();
        let sample = sample.join("\n");
        let name = format!("readme_line_{number}");
        if sample.contains("fn main()") {
            writeln!(code, "mod {name} {{\n{sample}\n}}")
        } else {
            let arguments = "client: Client, headers: HeaderMap, body: Vec<u8>";
            writeln!(
                code,
                "async fn {name}({arguments}) -> Result<()> {{\n{sample}\nOk(())\n}}"
            )
        }
        .expect("the code is a string");
    }
    assert!(!code.is_empty(), "the README has no Rust sample");
    let directory = env::var("OUT_DIR").expect("Cargo sets the directory");
    fs::write(Path::new(&directory).join("samples.rs"), code).expect("the directory exists");
}
