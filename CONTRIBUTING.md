# Contributing

Thanks for contributing to `neo-core`.

## Scope

- Keep `neo-core` pure.
- Do not add daemon, runtime, UI, DB, Tauri, Mind, or persistence concerns here.
- Keep Soul and Heart as the active systems.
- Keep `CoreState` as a snapshot only.
- Do not reintroduce central `CoreProcessor` or "Core brain" language.

## Workflow

Before proposing changes, run:

```bash
cargo fmt --all
cargo test
cargo clippy --workspace --all-targets -- -D warnings
```

## Design Guardrails

- Changes should preserve deterministic behavior.
- Prefer extending tests before extending behavior.
- Keep architecture changes explicit and deliberate.
