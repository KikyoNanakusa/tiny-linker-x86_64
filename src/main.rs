use std::{env, process};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use tiny_linker::error::LinkerError;
use tiny_linker::linker::Linker;

fn main() -> Result<(), LinkerError> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <output> <input1> [<input2> ...]", args[0]);
        process::exit(1);
    }

    let input_paths: Vec<&Path> = args[2..].iter().map(Path::new).collect();
    let inputs: Vec<Vec<u8>> = input_paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;

    let mut linker = Linker::default();
    let output = linker.link_to_file(inputs)?;

    let mut out = create_output_file(Path::new(&args[1]))?;
    out.write_all(&output)?;

    println!("Linked successfully: {}", args[1]);

    Ok(())
}

fn create_output_file(path: &Path) -> Result<std::fs::File, std::io::Error> {
    std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .create(true)
        .mode(0o755)
        .open(path)
}
