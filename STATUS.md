# SigmaOS-tempfile — Current Working & Connection Status

## Component

- **Name:** SigmaOS-tempfile
- **Description:** tempfile(1)-compatible safe temp file creator: TMPDIR, prefix/suffix/mode, literal -n names, O_EXCL collision retry (verified vs tempfile 5.17)
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `tempfile`, `sigmaos-tempfile`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `stable`
- **Next milestone:** mktemp(1) template mode (XXXXXXXXXX); --tmpdir long-opt alias; directory creation mode
- **Test evidence:** cargo test: 9 unit tests green; behavior verified vs tempfile 5.17; clippy -D warnings clean; fmt clean
- Declared next milestone: mktemp(1) template mode (XXXXXXXXXX); --tmpdir long-opt alias; directory creation mode
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
