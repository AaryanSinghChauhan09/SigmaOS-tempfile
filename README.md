# SigmaOS-tempfile

Category: system
Kind: library
Language: Rust

`tempfile(1)`-compatible safe temporary file creator. Creates a
uniquely-named file with `O_EXCL` semantics and prints its name:

- `-d DIR` directory (default `$TMPDIR` or `/tmp`)
- `-p PREFIX` name prefix (default `file`)
- `-s SUFFIX` name suffix
- `-m MODE` file mode (default `0600`)
- `-n FILE` literal filename (no random part)

Random part: 6 chars from `[A-Za-z0-9]` (glibc mkstemps charset),
collision retry, xorshift64* RNG (non-cryptographic).

## Usage

```sh
tempfile [-d DIR] [-p PREFIX] [-s SUFFIX] [-m MODE] [-n FILE]
```

## Library

`TempOpts`, `create`, `create_with`, `parse_args`, `parse_mode`,
`RANDOM_LEN`.

## What's next

- Declared next milestone: mktemp(1) template mode (XXXXXXXXXX); --tmpdir long-opt alias; directory creation mode
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-mktemp (if present) — template-based variant
- SigmaOS-run-parts — script directory runner
