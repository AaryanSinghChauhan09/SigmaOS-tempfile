# SigmaOS-tempfile

tempfile(1)-compatible safe temp file creator: TMPDIR, prefix/suffix/mode, literal -n names, O_EXCL collision retry (verified vs tempfile 5.17)

## Overview

`SigmaOS-tempfile` — tempfile(1)-compatible safe temp file creator: TMPDIR, prefix/suffix/mode, literal -n names, O_EXCL collision retry (verified vs tempfile 5.17). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
