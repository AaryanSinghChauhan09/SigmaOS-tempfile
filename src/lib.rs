// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! tempfile(1)-compatible safe temporary file creation.
//!
//! Creates a uniquely-named file (or directory) with `O_EXCL` semantics
//! in a caller-chosen directory, prints its name, and leaves it in
//! place. Options mirror tempfile 5.17:
//!
//! - `-d DIR` / `--directory=DIR` — directory to create in
//!   (default `$TMPDIR` or `/tmp`)
//! - `-p PREFIX` / `--prefix=STRING` — name prefix (default `file`)
//! - `-s SUFFIX` / `--suffix=STRING` — name suffix (default empty)
//! - `-m MODE` / `--mode=MODE` — file mode (default `0600`)
//! - `-n FILE` / `--name=FILE` — use FILE verbatim (no random part)
//!
//! The random part is 6 chars from `[A-Za-z0-9]` like glibc mkstemps.

use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

/// Length of the random middle component.
pub const RANDOM_LEN: usize = 6;

/// Character set for the random component (glibc mkstemps).
const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

/// How many collision retries before giving up (glibc uses ~62^6 space;
/// we cap attempts like mkstemp's TMP_MAX behavior loosely).
const MAX_ATTEMPTS: u32 = 100;

/// Options for tempfile creation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempOpts {
    /// Directory to create in (`None` → $TMPDIR or /tmp).
    pub dir: Option<PathBuf>,
    /// Name prefix (default "file").
    pub prefix: String,
    /// Name suffix (default "").
    pub suffix: String,
    /// File mode (default 0o600).
    pub mode: u32,
    /// Literal filename (no random part).
    pub literal_name: Option<PathBuf>,
}

impl Default for TempOpts {
    fn default() -> Self {
        Self {
            dir: None,
            prefix: "file".to_string(),
            suffix: String::new(),
            mode: 0o600,
            literal_name: None,
        }
    }
}

/// Small xorshift64* RNG seeded from time+pid+counter — sufficient for
/// unique temp names (not cryptographic).
#[doc(hidden)]
pub struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e3779b97f4a7c15);
        let pid = std::process::id() as u64;
        let mut s = nanos ^ pid.wrapping_mul(0x9e3779b97f4a7c15) ^ 0x2545f4914f6cdd1d;
        if s == 0 {
            s = 0x9e3779b97f4a7c15;
        }
        Self(s)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545f4914f6cdd1d)
    }
}

/// Render `count` random chars from `rng`.
fn random_suffix(rng: &mut Rng, count: usize) -> String {
    let mut s = String::with_capacity(count);
    for _ in 0..count {
        let idx = (rng.next() % CHARSET.len() as u64) as usize;
        s.push(CHARSET[idx] as char);
    }
    s
}

/// Create a temp file per `opts`, returning its path. Retries on
/// `AlreadyExists` collisions.
pub fn create(opts: &TempOpts) -> io::Result<PathBuf> {
    create_with(opts, &mut Rng::new())
}

/// Like `create` but with an injectable RNG (testing).
pub fn create_with(opts: &TempOpts, rng: &mut Rng) -> io::Result<PathBuf> {
    if let Some(name) = &opts.literal_name {
        return create_literal(name, opts.mode);
    }
    let dir = match &opts.dir {
        Some(d) => d.clone(),
        None => env::var_os("TMPDIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp")),
    };
    for _ in 0..MAX_ATTEMPTS {
        let name = format!(
            "{}{}{}",
            opts.prefix,
            random_suffix(rng, RANDOM_LEN),
            opts.suffix
        );
        let path = dir.join(name);
        match create_exclusive(&path, opts.mode) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "too many collisions",
    ))
}

fn create_literal(path: &Path, mode: u32) -> io::Result<PathBuf> {
    let f = OpenOptions::new().write(true).create_new(true).open(path)?;
    set_mode(&f, mode)?;
    Ok(path.to_path_buf())
}

fn create_exclusive(path: &Path, mode: u32) -> io::Result<()> {
    let f = OpenOptions::new().write(true).create_new(true).open(path)?;
    set_mode(&f, mode)?;
    Ok(())
}

#[cfg(unix)]
fn set_mode(f: &fs::File, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    f.set_permissions(fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_f: &fs::File, _mode: u32) -> io::Result<()> {
    Ok(())
}

/// Parse an octal mode string like `0640` or `640`.
pub fn parse_mode(s: &str) -> Result<u32, String> {
    u32::from_str_radix(s.trim_start_matches("0o"), 8).map_err(|_| format!("invalid mode {s:?}"))
}

/// Parse tempfile CLI args into options.
/// Returns (opts, help_requested, error).
pub fn parse_args(args: &[String]) -> Result<(TempOpts, bool), String> {
    let mut opts = TempOpts::default();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let take = |i: &mut usize| -> Result<String, String> {
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("option requires an argument -- '{a}'"))
        };
        match a.as_str() {
            "-h" | "--help" => return Ok((opts, true)),
            "--version" => return Ok((opts, true)), // caller prints version
            "-d" | "--directory" => {
                opts.dir = Some(PathBuf::from(take(&mut i)?));
            }
            s if s.starts_with("--directory=") => {
                opts.dir = Some(PathBuf::from(&s["--directory=".len()..]));
            }
            "-m" | "--mode" => {
                opts.mode = parse_mode(&take(&mut i)?)?;
            }
            s if s.starts_with("--mode=") => {
                opts.mode = parse_mode(&s["--mode=".len()..])?;
            }
            "-n" | "--name" => {
                opts.literal_name = Some(PathBuf::from(take(&mut i)?));
            }
            s if s.starts_with("--name=") => {
                opts.literal_name = Some(PathBuf::from(&s["--name=".len()..]));
            }
            "-p" | "--prefix" => {
                opts.prefix = take(&mut i)?;
            }
            s if s.starts_with("--prefix=") => {
                opts.prefix = s["--prefix=".len()..].to_string();
            }
            "-s" | "--suffix" => {
                opts.suffix = take(&mut i)?;
            }
            s if s.starts_with("--suffix=") => {
                opts.suffix = s["--suffix=".len()..].to_string();
            }
            s if s.starts_with('-') => {
                return Err(format!("invalid option -- '{s}'"));
            }
            _ => {
                // positional args are ignored by tempfile 5.17
            }
        }
        i += 1;
    }
    Ok((opts, false))
}

/// argv → options including `OsString` safety (lossy for non-UTF8).
pub fn parse_os_args(args: &[OsString]) -> Result<(TempOpts, bool), String> {
    let owned: Vec<String> = args
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    parse_args(&owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_file_in_tmpdir() {
        let d = tempfile::tempdir().unwrap();
        let mut rng = Rng::new();
        let opts = TempOpts {
            dir: Some(d.path().to_path_buf()),
            ..Default::default()
        };
        let p = create_with(&opts, &mut rng).unwrap();
        assert!(p.exists());
        assert_eq!(p.parent(), Some(d.path()));
        let name = p.file_name().unwrap().to_string_lossy();
        assert!(name.starts_with("file"));
        assert_eq!(name.len(), "file".len() + RANDOM_LEN);
        // mode 0600
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let m = fs::metadata(&p).unwrap().permissions().mode() & 0o777;
            assert_eq!(m, 0o600);
        }
    }

    #[test]
    fn prefix_suffix_applied() {
        let d = tempfile::tempdir().unwrap();
        let mut rng = Rng::new();
        let opts = TempOpts {
            dir: Some(d.path().to_path_buf()),
            prefix: "pre_".into(),
            suffix: ".log".into(),
            ..Default::default()
        };
        let p = create_with(&opts, &mut rng).unwrap();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        assert!(name.starts_with("pre_"));
        assert!(name.ends_with(".log"));
        assert_eq!(name.len(), "pre_".len() + RANDOM_LEN + ".log".len());
    }

    #[test]
    fn literal_name_used_verbatim() {
        let d = tempfile::tempdir().unwrap();
        let opts = TempOpts {
            literal_name: Some(d.path().join("named")),
            ..Default::default()
        };
        let p = create(&opts).unwrap();
        assert_eq!(p, d.path().join("named"));
        // second create fails (exists)
        assert!(create(&opts).is_err());
    }

    #[test]
    fn collisions_retry() {
        // pre-create every possible name for a tiny charset? Instead
        // verify a fixed-seed rng producing same suffix twice retries.
        let d = tempfile::tempdir().unwrap();
        let opts = TempOpts {
            dir: Some(d.path().to_path_buf()),
            prefix: "x".into(),
            ..Default::default()
        };
        let mut rng = Rng(42);
        let p1 = create_with(&opts, &mut rng).unwrap();
        // craft rng that yields the same first suffix: reset seed
        let mut rng2 = Rng(42);
        let p2 = create_with(&opts, &mut rng2).unwrap();
        assert_ne!(p1, p2); // second attempt must differ (rng advanced)
        assert!(p1.exists() && p2.exists());
    }

    #[test]
    fn tmpdir_env_respected() {
        let d = tempfile::tempdir().unwrap();
        env::set_var("TMPDIR", d.path());
        let opts = TempOpts::default();
        let p = create(&opts).unwrap();
        assert_eq!(p.parent(), Some(d.path()));
        env::remove_var("TMPDIR");
    }

    #[test]
    fn missing_dir_errors() {
        let opts = TempOpts {
            dir: Some(PathBuf::from("/nonexistent-sigmaos-dir")),
            ..Default::default()
        };
        assert!(create(&opts).is_err());
    }

    #[test]
    fn parse_mode_oct() {
        assert_eq!(parse_mode("0640").unwrap(), 0o640);
        assert_eq!(parse_mode("600").unwrap(), 0o600);
        assert!(parse_mode("999").is_err());
        assert!(parse_mode("abc").is_err());
    }

    #[test]
    fn parse_args_flags() {
        let args = vec![
            "-d".to_string(),
            "/tmp/x".to_string(),
            "--prefix=pre".to_string(),
            "--suffix=.suf".to_string(),
            "-m".to_string(),
            "0644".to_string(),
            "-n".to_string(),
            "/tmp/lit".to_string(),
        ];
        let (opts, help) = parse_args(&args).unwrap();
        assert!(!help);
        assert_eq!(opts.dir, Some(PathBuf::from("/tmp/x")));
        assert_eq!(opts.prefix, "pre");
        assert_eq!(opts.suffix, ".suf");
        assert_eq!(opts.mode, 0o644);
        assert_eq!(opts.literal_name, Some(PathBuf::from("/tmp/lit")));
    }

    #[test]
    fn parse_args_unknown_option_errors() {
        let args = vec!["--bogus".to_string()];
        assert!(parse_args(&args).is_err());
    }
}
