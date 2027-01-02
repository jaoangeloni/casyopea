# AGENTS.md

casyopea draws a Claude Code or Codex setup as an animated solar system of braille dots. It only ever reads those setups.

## Commands

```sh
cargo run                          # draws it in this terminal
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
scripts/package.sh x86_64-unknown-linux-musl   # the archive a release ships
```

## Structure

```
crates/
  sky/        the engine: a Setup goes in, a grid of colored braille cells comes out
    assets/   shapes, letters and logos, every bitmap drawn as text
  cli/        the `casyopea` binary
    src/reading/   the only code that knows where Claude Code and Codex keep things
```

- `sky` is pure: no files, no terminal, no clock. Time comes in as seconds.
- The engine speaks in `Ink` ("the color of a skill"), never in RGB. `Palette` turns ink into color for a dark or light background, and `cli/src/paint.rs` into what the terminal supports.
- `seating.rs` lists the forms each shape takes, from largest to smallest. `orbit.rs` moves crowded orbits apart, always with equal gaps, and shrinks their shapes only when there is no room left.
- `screen.rs` keeps the cursor at the top of the drawing between frames. A terminal that shrinks then cuts the drawing from below, instead of pushing copies of it into the scrollback.
- The star is the protagonist. A larger drawing gives room, not larger bodies.

## Rules

- Never write to `~/.claude`, `~/.codex` or a project, and never open the network. The only file written is `casyopea/settings.toml`, in the user's own config folder.
- Names read from disk are untrusted: they reach the screen only through `printable` in `sky/src/text.rs`, which strips control characters.
- Values from `env`, headers, commands and permission rules are never shown, except the model and its effort. Show counts and names.
- No comments. What a comment would say goes into a name: rename, extract a function, name the constant.
- Everything is in English: code, docs, commits and what the user sees.
- No `unsafe`. No `unwrap` outside tests.
- It has to stay light: around 1% of a core, 5 MB of memory and a 1 MB binary. Measure before adding a dependency.
- One Conventional Commit per subject.

## Recipes

Add a logo: append an entry to `crates/sky/assets/logos.txt` with its names, its color and a drawing up to 9 dots wide and tall. `#` is a dot; digits pick between several colors. If it cannot be recognized at that size, leave it out: the server shows its initial.

Add a shape: a variant in `Shape` and a place in `Element::shapes`, both in `shape.rs`, then its frames in `crates/sky/assets/shapes.txt`, up to 9 dots wide and tall, and in `small_shapes.txt`, up to 5. Each entry starts with `@ name frames-per-second order`, where the order lists the frames by position. Every shape but the logos moves a little. One that turns freely is math instead of frames, in `sketch.rs`, and a new star goes in `sun.rs`. The first shape of each element is the default.

Add a palette: a variant in `Palette`, with its colors for dark and light backgrounds, in `palette.rs`. The tests hold it to a 4.5:1 contrast on common terminals and to colors that can be told apart.

Show something new in the panel: a field in `Setup`, read in `reading/claude.rs` and `reading/codex.rs`, and a line in `facts`, in `panel.rs`.

Add a kind of body: `Kind` in `setup.rs`, its ring in `orbit.rs`, its color in each palette and its shapes in `shape.rs`. The compiler points at every `match`, but not at `Kind::ALL`, `Element::ALL` or `RINGS`: without them the new kind is never drawn.
