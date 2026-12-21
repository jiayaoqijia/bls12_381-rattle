// Runs the public test vectors for BLS12-381 and BLS signatures:
// ethereum/bls12-381-tests, and the `bls` folders of the cryptography specs and
// the consensus specs.

mod files;
mod inputs;
mod signatures;
mod tally;

use std::env;
use std::process::ExitCode;
use tally::Tally;

const USAGE: &str = "usage: vector_test FOLDER...";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().collect();
    if arguments.len() < 2 {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }
    let mut tally = Tally::new();
    for folder in &arguments[1..] {
        signatures::run(folder, &mut tally);
    }
    tally.print();
    if tally.failed() == 0 && tally.passed() > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
