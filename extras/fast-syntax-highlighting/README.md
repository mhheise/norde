# Norde for fast-syntax-highlighting

Themes for [fast-syntax-highlighting](https://github.com/zdharma-continuum/fast-syntax-highlighting),
an alternative to zsh-syntax-highlighting, one `.ini` per Norde variant. See the
[main README](../../README.md) for the palette and how the themes are generated.

The colors match the [zsh](../zsh/README.md) snippet's zsh-syntax-highlighting
styles. Command substitutions and `eval` keep Norde's colors rather than
switching to a second theme.

## Install

With the plugin loaded, choose the theme once; fast-theme remembers it for
future sessions:

```sh
# or norde_light.ini for the light variant
fast-theme ~/path/to/norde/extras/fast-syntax-highlighting/norde.ini
```

Run it again with the other file to switch variants. The
[zsh snippet](../zsh/README.md) still themes zsh-autosuggestions,
history-substring-search, and completion lists; its zsh-syntax-highlighting
settings are harmless if that plugin isn't loaded.

## Customize

Edit [`norde.toml`](../../norde.toml), run `cargo gen -f fsh` from the repo
root, and run `fast-theme` on the file again. Don't edit the themes here;
they're generated. [`src/formats/fsh.rs`](../../src/formats/fsh.rs) maps the
plugin's styles onto Norde's roles and slots.
