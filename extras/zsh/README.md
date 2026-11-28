# Norde for zsh

Colors for zsh's line editor and the plugins most zsh setups use, one sourceable
snippet per Norde variant. See the [main README](../../README.md) for the
palette and how the themes are generated.

- zsh's line editor: the selected region (vi visual mode), search matches, and
  pasted text, on the selection color
- [zsh-syntax-highlighting](https://github.com/zsh-users/zsh-syntax-highlighting):
  the command line as you type, matching the [fish theme](../fish/README.md),
  plus nested brackets if you enable its `brackets` highlighter
- [zsh-autosuggestions](https://github.com/zsh-users/zsh-autosuggestions):
  suggestions in the placeholder color
- [zsh-history-substring-search](https://github.com/zsh-users/zsh-history-substring-search):
  matches on the selection color
- Completion lists, colored like `ls` when
  [`LS_COLORS`](../ls-colors/README.md) is set

Using [fast-syntax-highlighting](../fast-syntax-highlighting/README.md)
instead? It has its own theme. For a prompt, see
[Starship](../starship/README.md).

zsh can't detect the terminal's light or dark mode, so pick the variant to
source. Its highlighting has no italics, so comments are muted but upright.

## Install

Source the snippet from `~/.zshrc`, before or after loading the plugins:

```sh
source ~/path/to/norde/extras/zsh/norde.zsh   # or norde_light.zsh
```

Source the `LS_COLORS` snippet first if you want colored completion lists.

With oh-my-zsh, copy the snippet into its custom folder instead, where it's
loaded automatically:

```sh
cp extras/zsh/norde.zsh "$ZSH_CUSTOM/"
```

Remove any `zle_highlight`, `ZSH_AUTOSUGGEST_HIGHLIGHT_STYLE`, or
`ZSH_HIGHLIGHT_STYLES` lines from `~/.zshrc` that come after it, since they
would override these colors.

To color brackets by nesting level, enable zsh-syntax-highlighting's `brackets`
highlighter:

```sh
ZSH_HIGHLIGHT_HIGHLIGHTERS=(main brackets)
```

## Customize

Edit [`norde.toml`](../../norde.toml), run `cargo gen -f zsh` from the repo
root, and open a new shell. Don't edit the snippets here; they're generated.
[`src/formats/zsh.rs`](../../src/formats/zsh.rs) maps the plugins' styles onto
Norde's roles and slots.
