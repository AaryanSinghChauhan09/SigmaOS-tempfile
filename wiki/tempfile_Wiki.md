# SigmaOS-tempfile Component Wiki

tempfile(1)-compatible safe temp file creator: TMPDIR, prefix/suffix/mode, literal -n names, O_EXCL collision retry (verified vs tempfile 5.17)

## Overview

SigmaOS-tempfile is a SigmaOS component. **Kind:** library · **Category:** system

**Provides:** `tempfile`, `sigmaos-tempfile`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 9 unit tests green; behavior verified vs tempfile 5.17; clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** mktemp(1) template mode (XXXXXXXXXX); --tmpdir long-opt alias; directory creation mode

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
