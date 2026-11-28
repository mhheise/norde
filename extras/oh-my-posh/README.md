# Norde for Oh My Posh

A powerline [Oh My Posh](https://ohmyposh.dev) prompt in Norde colors, with the
same layout and icons as the [Starship](../starship/README.md) prompt. Oh My
Posh works in zsh, bash, fish, PowerShell, and other shells. See the
[main README](../../README.md) for the palette and how the themes are
generated.

The icons need a [Nerd Font](https://www.nerdfonts.com).

## Install

Point Oh My Posh at the config in your shell's startup file. For zsh, in
`~/.zshrc`:

```sh
NORDE=~/path/to/norde
eval "$(oh-my-posh init zsh --config $NORDE/extras/oh-my-posh/norde.omp.json)"
```

Other shells use the same `--config` flag; see
[Oh My Posh's prompt docs](https://ohmyposh.dev/docs/installation/prompt).

## Pick a variant

The config holds a palette for each variant and uses Norde by default. To use
Norde Light, set `NORDE_VARIANT` before the prompt loads:

```sh
export NORDE_VARIANT=norde_light
```

Oh My Posh reads it each time it draws the prompt, so changing it in a running
shell switches the colors immediately.

## Customize

Each segment has its own palette entry (`os`, `directory`, `git`, `language`,
`environment`, and `time`), as do `segment_text` and the prompt symbol
(`success` and `error`), matching the Starship config. Edit
[`norde.toml`](../../norde.toml) and run `cargo gen -f omp` from the repo root.
Don't edit `norde.omp.json`; it's generated.
[`src/formats/omp.rs`](../../src/formats/omp.rs) defines the layout.
