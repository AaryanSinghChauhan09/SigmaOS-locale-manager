# SigmaOS-locale-manager

> Locale manager for SigmaOS

Manages system locale settings — locale list/set, locale archive chains,
and resolution against the installed locale database.

## Details

- **Kind:** binary (`sigmaos_locale_manager`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-locale-manager <list|set|add|resolve|chain> [locale] [path]
sigmaos-locale-manager --help
```

`set` writes the system locale configuration; `chain` manages the locale
fallback/archive ordering; `resolve` validates a locale name against the
installed locale archive.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-timezone-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-timezone-manager)
- [SigmaOS-locale-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-locale-manager)
