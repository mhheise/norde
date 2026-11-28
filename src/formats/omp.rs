//! Oh My Posh prompt
//!
//! See: <https://ohmyposh.dev/docs/configuration/general>
//!
//! One config for the whole family: the same powerline layout as the Starship
//! prompt, with one palette per variant. `NORDE_VARIANT` picks a palette by
//! slug at runtime (`norde_light`, say); unset, the first variant is used.
//! Icons match the Starship prompt's.

use anyhow::{Result, bail};
use serde_json::{Map, Value, json};

use super::Renderer;
use super::starship::palette;
use crate::theme::{Family, Variant, slug};

pub struct Omp;

const SCHEMA: &str =
    "https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/main/themes/schema.json";

/// Powerline arrow, and the rounded caps at each end of the bar.
const ARROW: &str = "\u{e0b0}";
const LEFT_CAP: &str = "\u{e0b6}";
const RIGHT_CAP: &str = "\u{e0b4}";

/// Language segments and their icons, matching the Starship prompt.
const LANGUAGES: &[(&str, &str)] = &[
    ("node", "\u{e718}"),
    ("bun", "\u{e76f}"),
    ("rust", "\u{e7a8}"),
    ("go", "\u{e627}"),
    ("php", "\u{e608}"),
    ("java", "\u{e256}"),
    ("kotlin", "\u{e634}"),
    ("haskell", "\u{e61f}"),
    ("python", "\u{e606}"),
];

impl Renderer for Omp {
    fn name(&self) -> &'static str {
        "omp"
    }

    fn render(&self, _family: &Family, variants: &[Variant]) -> Result<String> {
        let Some(first) = variants.first() else {
            bail!("no variants to render");
        };
        let palette_of = |v: &Variant| -> Value {
            Value::Object(
                palette(v)
                    .iter()
                    .map(|(k, c)| ((*k).to_owned(), json!(c.hex_rgb())))
                    .collect(),
            )
        };
        let list: Map<String, Value> = variants
            .iter()
            .map(|v| (slug(&v.name), palette_of(v)))
            .collect();

        let segment = |kind: &str, bg: &str| {
            json!({
                "type": kind,
                "style": "powerline",
                "powerline_symbol": ARROW,
                "foreground": "p:segment_text",
                "background": format!("p:{bg}"),
            })
        };
        let mut bar = vec![
            json!({
                "type": "os",
                "style": "diamond",
                "leading_diamond": LEFT_CAP,
                "foreground": "p:segment_text",
                "background": "p:os",
                "template": "{{ .Icon }} {{ .UserName }} ",
            }),
            merge(
                segment("path", "directory"),
                json!({
                    "options": { "style": "agnoster_short", "max_depth": 3 },
                    "template": " {{ .Path }} ",
                }),
            ),
            merge(
                segment("git", "git"),
                json!({
                    "options": { "fetch_status": true, "branch_icon": "\u{f418} " },
                    "template": " {{ .HEAD }}{{ if .Working.Changed }} {{ .Working.String }}{{ end }}{{ if .Staging.Changed }} {{ .Staging.String }}{{ end }} ",
                }),
            ),
        ];
        bar.extend(LANGUAGES.iter().map(|(kind, icon)| {
            // Python also shows the active virtual environment, as Starship does.
            let venv = if *kind == "python" {
                "{{ if .Venv }} ({{ .Venv }}){{ end }}"
            } else {
                ""
            };
            merge(
                segment(kind, "language"),
                json!({ "template": format!(" {icon} {{{{ .Full }}}}{venv} ") }),
            )
        }));
        bar.push(merge(
            segment("docker", "environment"),
            json!({ "template": " \u{f308} {{ .Context }} " }),
        ));
        bar.push(json!({
            "type": "time",
            "style": "diamond",
            "trailing_diamond": RIGHT_CAP,
            "foreground": "p:segment_text",
            "background": "p:time",
            "options": { "time_format": "15:04" },
            "template": " \u{f43a} {{ .CurrentDate | date .Format }} ",
        }));
        bar.push(json!({
            "type": "executiontime",
            "style": "plain",
            "foreground": "p:time",
            "options": { "threshold": 2000 },
            "template": " in {{ .FormattedMs }}",
        }));

        let doc = json!({
            "$schema": SCHEMA,
            "version": 4,
            "final_space": true,
            "palette": palette_of(first),
            "palettes": {
                "template": "{{ .Env.NORDE_VARIANT }}",
                "list": list,
            },
            "blocks": [
                { "type": "prompt", "alignment": "left", "segments": bar },
                {
                    "type": "prompt",
                    "alignment": "left",
                    "newline": true,
                    "segments": [{
                        "type": "text",
                        "style": "plain",
                        "foreground": "p:success",
                        "foreground_templates": ["{{ if gt .Code 0 }}p:error{{ end }}"],
                        "template": "❯",
                    }],
                },
            ],
        });
        let mut out = serde_json::to_string_pretty(&doc)?;
        out.push('\n');
        Ok(out)
    }
}

/// `base` with `extra`'s keys added.
fn merge(mut base: Value, extra: Value) -> Value {
    if let (Value::Object(b), Value::Object(e)) = (&mut base, extra) {
        b.extend(e);
    }
    base
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// Every `p:` color reference resolves in every palette, and each variant
    /// has a palette under its slug.
    #[test]
    fn palette_references_resolve() {
        let spec = Path::new(env!("CARGO_MANIFEST_DIR")).join("norde.toml");
        let family = Family::load(&spec).unwrap();
        let out = Omp.render(&family, &family.variants).unwrap();
        let doc: Value = serde_json::from_str(&out).unwrap();
        let list = doc["palettes"]["list"].as_object().unwrap();
        for v in &family.variants {
            assert!(list.contains_key(&slug(&v.name)), "{}", v.name);
        }
        let mut refs: Vec<&str> = out
            .split("p:")
            .skip(1)
            .map(|rest| {
                rest.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap()
            })
            .collect();
        refs.sort_unstable();
        refs.dedup();
        assert!(refs.len() >= 8, "{refs:?}");
        for palette in list.values().chain([&doc["palette"]]) {
            for r in &refs {
                assert!(palette.get(r).is_some(), "p:{r} is not in a palette");
            }
        }
    }
}
