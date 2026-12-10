// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! tempfile — create a temporary file safely and print its name.

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use sigmaos_tempfile::{create, parse_os_args};

const USAGE: &str = "Usage: tempfile [OPTION]\n\n\
Create a temporary file in a safe manner.\n\n\
  -d, --directory=DIR  place temporary file in DIR\n\
  -m, --mode=MODE      open with MODE instead of 0600\n\
  -n, --name=FILE      use FILE instead of tempnam(3)\n\
  -p, --prefix=STRING  set temporary file's prefix to STRING\n\
  -s, --suffix=STRING  set temporary file's suffix to STRING\n\
      --help           display this help and exit\n\
      --version        output version information and exit\n";

const VERSION: &str = "tempfile (SigmaOS) 5.17\n";

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let (opts, help) = match parse_os_args(&args) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("tempfile: {e}");
            eprint!("{USAGE}");
            return ExitCode::from(1);
        }
    };
    if help {
        // --version vs --help disambiguation: check raw args
        if args.iter().any(|a| a == "--version") {
            print!("{VERSION}");
        } else {
            eprint!("{USAGE}");
        }
        return ExitCode::SUCCESS;
    }
    match create(&opts) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            // match tempfile's terse error style: "open: File exists"
            let msg = if e.kind() == std::io::ErrorKind::AlreadyExists {
                "open: File exists".to_string()
            } else {
                format!("{}: {e}", e.kind())
            };
            eprintln!("tempfile: {msg}");
            ExitCode::from(1)
        }
    }
}
