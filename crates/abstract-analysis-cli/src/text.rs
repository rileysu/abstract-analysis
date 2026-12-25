//! The report as text, for reading.

use std::fmt::Write;

use abstract_analysis::{Evidence, Metrics, Outcome, Report};
use serde_json::Value;

const EVIDENCE_SHOWN: usize = 10;

pub(crate) fn render(report: &Report) -> String {
    let mut text = String::new();
    if let Some(warning) = report.warning {
        text = format!("warning: {warning}\n");
    }
    for (language, metrics) in &report.languages {
        section(&mut text, &name(language), metrics);
    }
    section(&mut text, "combined", &report.combined);
    text
}

/// The name that the JSON gives a language, metric or figure.
fn name(value: &impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => name,
        _ => unreachable!("names serialize as strings"),
    }
}

fn section(text: &mut String, title: &str, metrics: &Metrics) {
    // Writing to a `String` cannot fail.
    let _ = writeln!(text, "{title}");
    for (metric, outcome) in metrics.iter() {
        let metric = name(&metric);
        match outcome {
            Outcome::Value(measured) => {
                let number = measured.number;
                let _ = match measured.functions {
                    Some(functions) => {
                        let sloc = measured.sloc;
                        writeln!(
                            text,
                            "  {metric} {number} (sloc {sloc}, functions {functions})"
                        )
                    }
                    None => writeln!(text, "  {metric} {number}"),
                };
                for evidence in measured.evidence.iter().take(EVIDENCE_SHOWN) {
                    line(text, evidence);
                }
            }
            Outcome::NoValue(reason) => {
                let _ = writeln!(text, "  {metric} has no value: {}", name(reason));
            }
            Outcome::Withheld(errors) => {
                let _ = writeln!(text, "  {metric} is withheld");
                for error in errors {
                    let _ = writeln!(text, "    {}:{}", error.path.display(), error.line);
                }
            }
        }
    }
}

fn line(text: &mut String, evidence: &Evidence) {
    let places: Vec<_> = evidence
        .places
        .iter()
        .map(|place| {
            let path = place.path.display();
            let lines = format!("{}-{}", place.lines.start, place.lines.end);
            match &place.function {
                Some(function) => format!("{path}:{lines} {function}"),
                None => format!("{path}:{lines}"),
            }
        })
        .collect();
    let figures: Vec<_> = evidence
        .figures
        .iter()
        .map(|figure| format!("{} {}", name(&figure.kind), figure.value))
        .collect();
    let _ = writeln!(text, "    {}  {}", places.join(", "), figures.join(", "));
}
