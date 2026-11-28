//! fast-syntax-highlighting theme for zsh
//!
//! See: <https://github.com/zdharma-continuum/fast-syntax-highlighting/blob/master/THEME_GUIDE.md>
//!
//! One `.ini` theme per variant, loaded with `fast-theme`, so configure the
//! path with `{slug}`. The mapping matches the zsh-syntax-highlighting colors.
//! `secondary` is empty, so command substitutions and `eval` keep Norde's
//! colors instead of switching to another theme.

use std::fmt::Write;

use anyhow::{Result, bail};

use super::Renderer;
use crate::color::Color;
use crate::theme::{Family, Style, Variant};

pub struct Fsh;

fn fg(c: Color) -> String {
    c.hex_rgb()
}

fn role(s: &Style) -> String {
    let mut v = fg(s.color);
    if s.bold {
        v.push_str(",bold");
    }
    v
}

fn bold(c: Color) -> String {
    format!("{},bold", fg(c))
}

impl Renderer for Fsh {
    fn name(&self) -> &'static str {
        "fsh"
    }

    fn render(&self, _family: &Family, variants: &[Variant]) -> Result<String> {
        let [v] = variants else {
            bail!(
                "a fast-syntax-highlighting theme holds one variant; put `{{slug}}` in its output path"
            );
        };
        let (x, ui) = (&v.syntax, &v.ui);
        let error = ui.status.error;
        let subtle_bg = format!("bg:{}", ui.surface.selection.hex_rgb());
        let command = role(&x.function);

        let sections: Vec<(&str, Vec<(&str, String)>)> = vec![
            (
                "base",
                vec![
                    ("default", "none".into()),
                    ("unknown-token", bold(error)),
                    ("commandseparator", role(&x.punctuation)),
                    ("redirection", role(&x.constant)),
                    ("here-string-tri", role(&x.constant)),
                    ("here-string-text", role(&x.string)),
                    ("here-string-var", role(&x.string_special)),
                    ("exec-descriptor", bold(x.constant.color)),
                    ("comment", role(&x.comment)),
                    ("correct-subtle", fg(x.keyword.color)),
                    ("incorrect-subtle", fg(error)),
                    ("subtle-separator", role(&x.punctuation)),
                    ("subtle-bg", subtle_bg.clone()),
                    ("secondary", String::new()),
                    ("recursive-base", "none".into()),
                ],
            ),
            (
                "command-point",
                vec![
                    ("reserved-word", role(&x.keyword_control)),
                    ("subcommand", command.clone()),
                    ("alias", command.clone()),
                    ("suffix-alias", command.clone()),
                    ("global-alias", command.clone()),
                    ("builtin", command.clone()),
                    ("function", command.clone()),
                    ("command", command.clone()),
                    ("precommand", format!("{command},underline")),
                    ("hashed-command", command),
                    ("single-sq-bracket", role(&x.keyword)),
                    ("double-sq-bracket", role(&x.keyword)),
                    ("double-paren", role(&x.keyword)),
                ],
            ),
            (
                "paths",
                vec![
                    ("path", "underline".into()),
                    ("pathseparator", String::new()),
                    ("path-to-dir", format!("{},underline", fg(x.keyword.color))),
                    ("globbing", role(&x.string_special)),
                    ("globbing-ext", bold(x.string_special.color)),
                ],
            ),
            (
                "brackets",
                vec![
                    ("paired-bracket", subtle_bg.clone()),
                    ("bracket-level-1", bold(x.keyword.color)),
                    ("bracket-level-2", bold(x.ty.color)),
                    ("bracket-level-3", bold(x.constant.color)),
                ],
            ),
            (
                "arguments",
                vec![
                    ("single-hyphen-option", role(&x.variable)),
                    ("double-hyphen-option", role(&x.variable)),
                    ("back-quoted-argument", "none".into()),
                    ("single-quoted-argument", role(&x.string)),
                    ("double-quoted-argument", role(&x.string)),
                    ("dollar-quoted-argument", role(&x.string)),
                    ("optarg-string", role(&x.string)),
                    ("optarg-number", role(&x.constant)),
                ],
            ),
            (
                "in-string",
                vec![
                    ("back-dollar-quoted-argument", role(&x.string_special)),
                    (
                        "back-or-dollar-double-quoted-argument",
                        role(&x.string_special),
                    ),
                ],
            ),
            (
                "other",
                vec![
                    ("variable", role(&x.variable_special)),
                    ("assign", "none".into()),
                    ("assign-array-bracket", role(&x.punctuation)),
                    ("history-expansion", bold(x.constant.color)),
                ],
            ),
            (
                "math",
                vec![
                    ("mathvar", role(&x.variable_special)),
                    ("mathnum", role(&x.constant)),
                    ("matherr", fg(error)),
                ],
            ),
            (
                "for-loop",
                vec![
                    ("forvar", role(&x.variable_special)),
                    ("fornum", role(&x.constant)),
                    ("foroper", role(&x.operator)),
                    ("forsep", bold(x.punctuation.color)),
                ],
            ),
            (
                "case",
                vec![
                    ("case-input", role(&x.variable_special)),
                    ("case-parentheses", role(&x.punctuation)),
                    ("case-condition", subtle_bg),
                ],
            ),
        ];

        let mut out = format!("; {}: generated by themegen; do not edit.\n", v.name);
        for (section, entries) in sections {
            writeln!(out, "\n[{section}]")?;
            let width = entries.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
            for (key, value) in entries {
                let line = format!("{key:width$} = {value}");
                writeln!(out, "{}", line.trim_end())?;
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::Path;

    use super::*;

    /// Every key appears once and every value is a style fast-theme accepts:
    /// `none`, attributes, or a hex color (optionally `bg:`).
    #[test]
    fn keys_are_unique_and_values_valid() {
        let spec = Path::new(env!("CARGO_MANIFEST_DIR")).join("norde.toml");
        let family = Family::load(&spec).unwrap();
        for v in &family.variants {
            let out = Fsh.render(&family, std::slice::from_ref(v)).unwrap();
            let mut seen = HashSet::new();
            for line in out.lines().filter(|l| l.contains(" =")) {
                let (key, value) = line.split_once(" =").unwrap();
                assert!(seen.insert(key.trim()), "duplicate {key}");
                for word in value.trim().split(',').filter(|w| !w.is_empty()) {
                    let ok = ["none", "bold", "underline"].contains(&word)
                        || word.trim_start_matches("bg:").parse::<Color>().is_ok();
                    assert!(ok, "{}: {line}", v.name);
                }
            }
        }
    }
}
