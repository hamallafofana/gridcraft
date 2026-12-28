//! The query results shown as they are (workbook statistics, error checking, a formula's steps,
//! accessibility): one line per value, in the interface language, formulas in the formula language.

use gridcraft_engine::formula::{self, FormulaLocale};
use serde_json::Value as Json;

use crate::i18n::Language;

/// Keys and fixed words are looked up as `report|key`; one without a translation shows as it is.
fn word(lang: Language, key: &str) -> String {
    lang.tr(&format!("report|{key}")).to_string()
}

fn formula_text(locale: FormulaLocale, text: &str) -> String {
    let (sign, body) = text.strip_prefix('=').map_or(("", text), |b| ("=", b));
    let shown = formula::parse(body).ok().and_then(|e| formula::print_input(&e, locale, |_| false).ok());
    format!("{sign}{}", shown.unwrap_or_else(|| body.to_string()))
}

fn value_text(lang: Language, locale: FormulaLocale, key: &str, v: &Json) -> String {
    match v {
        Json::Null => "–".into(),
        Json::Bool(b) => locale.boolean_name(*b).into(),
        Json::Number(n) => n.to_string().replace('.', &locale.decimal_separator().to_string()),
        Json::String(s) if matches!(key, "formula" | "expression") => formula_text(locale, s),
        Json::String(s) if key == "error" => locale.error_prefix(s).map_or(s.as_str(), |(e, _)| locale.error_name(e)).into(),
        Json::String(s) if key == "issue" => word(lang, s),
        Json::String(s) => s.clone(),
        // A value as the engine describes it: an error, or an array too long to write out here.
        Json::Object(o) if o.get("error").is_some_and(Json::is_string) => {
            let error = o.get("error").and_then(Json::as_str).unwrap_or_default();
            gridcraft_engine::core::CellError::parse(error).map_or(error, |e| locale.error_name(e)).into()
        }
        Json::Array(_) | Json::Object(_) => super::function_arguments::show_value(v, locale),
    }
}

/// The lines of a report: how far each is indented, and its text.
pub(super) fn lines(lang: Language, locale: FormulaLocale, v: &Json) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let entry = |o: &serde_json::Map<String, Json>| {
        let order = ["sheet", "cell", "expression", "author", "issue", "object", "error", "formula", "value", "text", "count"];
        let known = order.iter().filter_map(|k| o.get(*k).map(|v| value_text(lang, locale, k, v)));
        known.collect::<Vec<_>>().join("  ·  ")
    };
    let list = |out: &mut Vec<(usize, String)>, level: usize, rows: &[Json]| {
        if rows.is_empty() {
            out.push((level, word(lang, "None")));
        }
        for r in rows {
            out.push((level, r.as_object().map_or_else(|| value_text(lang, locale, "", r), &entry)));
        }
    };
    match v {
        Json::Array(rows) => list(&mut out, 0, rows),
        Json::Object(o) => {
            for (k, v) in o {
                match v {
                    Json::Object(inner) if !inner.contains_key("error") => {
                        out.push((0, word(lang, k)));
                        for (k, v) in inner {
                            out.push((1, format!("{}{} {}", word(lang, k), lang.tr("report|:"), value_text(lang, locale, k, v))));
                        }
                    }
                    Json::Array(rows) => {
                        out.push((0, word(lang, k)));
                        list(&mut out, 1, rows);
                    }
                    _ => out.push((0, format!("{}{} {}", word(lang, k), lang.tr("report|:"), value_text(lang, locale, k, v)))),
                }
            }
        }
        Json::Null => out.push((0, word(lang, "None"))),
        _ => out.push((0, value_text(lang, locale, "", v))),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reports_read_in_french() {
        let shown = |v: Json| lines(Language::Fr, FormulaLocale::Fr, &v).into_iter().map(|(_, l)| l).collect::<Vec<_>>();
        let errors = shown(json!({"errors": [{"sheet": "Feuil1", "cell": "B2", "error": "#VALUE!", "formula": "=SUM(A1,1.5)"}], "circular": []}));
        assert!(errors.contains(&"Feuil1  ·  B2  ·  #VALEUR!  ·  =SOMME(A1;1,5)".to_string()), "{errors:?}");
        assert!(errors.contains(&"Rien à signaler".to_string()), "{errors:?}");
        let steps = shown(json!({"formula": "=1/0", "steps": [], "result": {"error": "#DIV/0!"}}));
        assert!(steps.contains(&"Résultat\u{a0}: #DIV/0!".to_string()), "{steps:?}");
        let stats = shown(json!({"sheet": {"cellsWithData": 15}, "workbook": {"sheets": 1}}));
        assert_eq!(stats, ["Feuille", "Cellules avec données\u{a0}: 15", "Classeur", "Feuilles\u{a0}: 1"]);
    }
}
