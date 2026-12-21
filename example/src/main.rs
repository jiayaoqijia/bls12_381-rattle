// Copyright 2026 The bls12_381-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The program's root for Cargo.

mod signing;

use std::process::ExitCode;

fn main() -> ExitCode {
    signing::main()
}
