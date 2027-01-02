# Contributing

Thank you for wanting to make casyopea better. Small changes are the easiest to take in.

## Before you start

- A bug: open an issue with your system, your terminal and what `casyopea --version` prints.
- A missing logo or a new shape: go ahead and send it, both are drawn as text.
- Anything larger, such as a new option or a new kind of body: open an issue first, so we can agree on it.

## Making the change

[AGENTS.md](AGENTS.md) has the structure, the rules and recipes for the usual changes. The ones people trip on:

- casyopea only reads. It never writes to `~/.claude`, `~/.codex` or a project, and never opens the network.
- No comments in the code: a good name says it instead.
- No `unwrap` outside tests, no `unsafe`.
- It stays light. Measure before adding a dependency.

Before you open the pull request:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Use one [Conventional Commit](https://www.conventionalcommits.org) per subject, such as `feat(logos): add Linear`.

## License

By contributing, you agree that your work is released under the [MIT License](LICENSE).
