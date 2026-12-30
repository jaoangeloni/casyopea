<div align="center">

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/sky-light.webp" />
  <img src="docs/sky-dark.webp" width="100%" alt="A star spins in the center of a terminal. Hooks, skills, subagents, workflows, plugins and MCP logos orbit it, next to a list that counts and names each of them." />
</picture>

# Casyopea

**Your Claude Code or Codex setup, drawn as a solar system in the terminal.**

[![Release](https://img.shields.io/github/v/release/jaoangeloni/casyopea?color=e8a24a&label=release)](https://github.com/jaoangeloni/casyopea/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/jaoangeloni/casyopea/ci.yml?branch=main&color=e8a24a&label=checks)](https://github.com/jaoangeloni/casyopea/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-e8a24a)](LICENSE)

</div>

A `neofetch`-like tool for your coding agent. The star is the agent, and your hooks, skills, subagents, workflows,
plugins and MCP servers orbit it, with a list that counts and names them.

## No two setups look the same

<table>
  <tr>
    <td width="50%"><img src="docs/setup-first.webp" alt="On a light terminal, an eclipse with one hook, three skills and two MCP logos around it" /></td>
    <td width="50%"><img src="docs/setup-codex.webp" alt="A burst star with 16 skills, six subagents, five plugins and nine MCP logos in orbit" /></td>
  </tr>
  <tr>
    <td align="center">The first week</td>
    <td align="center">Living in Codex</td>
  </tr>
  <tr>
    <td><img src="docs/setup-heavy.webp" alt="On a teal terminal, a black hole spiral inside five full orbits, with 58 skills, 22 plugins and 24 MCP servers" /></td>
    <td><img src="docs/setup-extreme.webp" alt="On a purple terminal, a nebula inside belts made of 1,200 skills, 150 subagents and 120 hooks" /></td>
  </tr>
  <tr>
    <td align="center">One more plugin won't hurt</td>
    <td align="center">1,200 skills later</td>
  </tr>
</table>

## Install

With npm, on Linux or Windows:

```sh
npx casyopea                    # try it without installing
npm install --global casyopea   # install it
```

Without Node, on Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/jaoangeloni/casyopea/main/install.sh | sh
```

On Windows, in [Windows Terminal](https://aka.ms/terminal):

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://raw.githubusercontent.com/jaoangeloni/casyopea/main/install.ps1 | iex"
```

Both check the checksum and install to `~/.local/bin` or `%LOCALAPPDATA%\Programs\casyopea`. You can also download it
from the [latest release](https://github.com/jaoangeloni/casyopea/releases/latest), or build it with
[Rust](https://rustup.rs) 1.88 or newer:

```sh
cargo install --locked --git https://github.com/jaoangeloni/casyopea casyopea
```

## Use

```sh
casyopea
```

The keys are listed on the screen. `C` opens the settings: the agent, the detail, four palettes and a shape for each
kind of body. Choices are saved in `casyopea/settings.toml` in your config folder. `Q` quits.

It reads the folder you are in, so a project with its own skills gets its own system.

## Privacy

Casyopea only reads. It never changes your setup, never runs your hooks and never opens the network. Commands, tokens and
environment variables are never shown, but the names of your skills and servers are, so look before you share a
screenshot.

## Where it works

Linux and Windows 10 or newer. The downloads are for x86_64; on other machines, build it with Rust. Inside WSL it shows
the WSL setup.

It needs a UTF-8 terminal and a font with braille characters. On Windows, that means Windows Terminal or Warp. The classic
PowerShell and Command Prompt windows show the dots as question marks. With 256 or 16 colors, the palettes are
approximated.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). A missing logo or a new shape is a good first change:
both are drawn as text in [`logos.txt`](crates/sky/assets/logos.txt) and [`shapes.txt`](crates/sky/assets/shapes.txt).

## License

[MIT](LICENSE) © João Angeloni

Logos are drawn after [Simple Icons](https://simpleicons.org) and belong to their owners. Casyopea is not affiliated with
Anthropic, OpenAI or any of the brands it draws.
