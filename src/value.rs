// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - src/value.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The numeric reading of a value with a unit, so that `3.3 V`, `3,3 V` and `3300 mV` are the same value and two sources that wrote it differently do not look
//! like a conflict.
//!
//! The reading is deliberately narrow: a number (with a point or one comma as the decimal sign), an optional space and a unit that is a known base unit with an
//! optional SI prefix. Anything else is not read, and a value that is not read is only ever compared as text, so a doubtful value can show a conflict that is not
//! one but never hides one that is. A comma or a point that could be a thousands separator (`1,000`, `4.700`) is not read at all. The comparison allows only the error of the
//! arithmetic (a relative `1e-9`), never a tolerance of the measurement: `3.3 V` and `3.30001 V` are different values.

/// A number in the base unit, with the name of the unit (empty for a number without one).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quantity {
    /// The value in the base unit (volts, ohms, farads...).
    pub value: f64,
    /// The base unit, `ohm` for every spelling of the ohm; empty when the text is only a number.
    pub unit: &'static str,
}

/// The relative difference that is only the error of the arithmetic.
const ARITHMETIC: f64 = 1e-9;

fn base_unit(text: &str) -> Option<&'static str> {
    Some(match text {
        "V" => "V",
        "A" => "A",
        "W" => "W",
        "F" => "F",
        "H" => "H",
        "Hz" => "Hz",
        "s" => "s",
        "m" => "m",
        "ohm" | "\u{3a9}" | "\u{2126}" => "ohm",
        _ => return None,
    })
}

fn prefix_factor(c: char) -> Option<f64> {
    Some(match c {
        'p' => 1e-12,
        'n' => 1e-9,
        'u' | '\u{b5}' | '\u{3bc}' => 1e-6,
        'm' => 1e-3,
        'k' => 1e3,
        'M' => 1e6,
        'G' => 1e9,
        _ => return None,
    })
}

/// The factor to the base unit and the base unit of the text of a unit. An empty text is a number without a unit.
fn unit(text: &str) -> Option<(f64, &'static str)> {
    if text.is_empty() {
        return Some((1.0, ""));
    }
    if let Some(base) = base_unit(text) {
        return Some((1.0, base));
    }
    let mut chars = text.chars();
    let first = chars.next()?;
    let factor = prefix_factor(first)?;
    base_unit(chars.as_str()).map(|base| (factor, base))
}

/// The number of the start of a value: digits with a point or one comma, and a sign at the start.
fn number(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty()
        || !digits
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return None;
    }
    let (points, commas) = (digits.matches('.').count(), digits.matches(',').count());
    if points > 1 || commas > 1 || (points == 1 && commas == 1) {
        return None;
    }
    // `1,000` and `4.700` are thousands in one country and one and a bit in another: neither is read (a number that starts with a zero, as `0,001`, is never grouped)
    if let Some((before, after)) = digits.split_once(['.', ',']) {
        if after.len() == 3 && (1..=3).contains(&before.len()) && !before.starts_with('0') {
            return None;
        }
    }
    let n: f64 = text.replace(',', ".").parse().ok()?;
    n.is_finite().then_some(n)
}

/// Read a value: a number, an optional space and a known unit. `None` when the text is anything else.
pub fn parse(text: &str) -> Option<Quantity> {
    let text = text.trim();
    let split = text
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '+' | '-')))
        .unwrap_or(text.len());
    let (n, rest) = text.split_at(split);
    let value = number(n)?;
    let (factor, unit) = unit(rest.trim_start_matches([' ', '\u{a0}']))?;
    let value = value * factor;
    value.is_finite().then_some(Quantity { value, unit })
}

fn close(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= ARITHMETIC * a.abs().max(b.abs())
}

/// Whether two texts are the same value: the same text once trimmed, or two values that are read, in the same base unit, and equal but for the arithmetic.
pub fn same(a: &str, b: &str) -> bool {
    if a.trim() == b.trim() {
        return true;
    }
    match (parse(a), parse(b)) {
        (Some(x), Some(y)) => x.unit == y.unit && close(x.value, y.value),
        _ => false,
    }
}

/// The values that are really different, each by its first text in alphabetical order. With `numeric` off this is the sorted list of the different texts (trimmed);
/// with it on, texts that are the same value (see [`same`]) count once.
pub fn distinct<'a>(values: &[&'a str], numeric: bool) -> Vec<&'a str> {
    let mut texts: Vec<&'a str> = values.iter().map(|v| v.trim()).collect();
    texts.sort_unstable();
    texts.dedup();
    if !numeric {
        return texts;
    }
    let mut kept: Vec<&'a str> = Vec::new();
    for text in texts {
        if !kept.iter().any(|k| same(k, text)) {
            kept.push(text);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(text: &str) -> (f64, &'static str) {
        let v = parse(text).unwrap_or_else(|| panic!("{text} is not read"));
        (v.value, v.unit)
    }

    #[test]
    fn a_value_is_read_with_its_unit_and_its_prefix() {
        assert_eq!(q("3.3 V"), (3.3, "V"));
        assert_eq!(q("3,3 V"), (3.3, "V"));
        assert_eq!(q("3.3V"), (3.3, "V"));
        assert_eq!(q("  3.3\u{a0}V "), (3.3, "V"));
        assert_eq!(q("-5 V"), (-5.0, "V"));
        assert_eq!(q("+5 V"), (5.0, "V"));
        assert_eq!(q(".5 A"), (0.5, "A"));
        assert_eq!(q("42"), (42.0, ""));
        assert_eq!(q("100 kohm"), (100_000.0, "ohm"));
        assert_eq!(q("4.7 k\u{3a9}"), (4700.0, "ohm"));
        assert_eq!(q("4.7 k\u{2126}"), (4700.0, "ohm"));
        assert_eq!(q("10 uF").1, "F");
        assert_eq!(q("10 \u{b5}F").0, q("10 uF").0);
        assert_eq!(q("10 \u{3bc}F").0, q("10 uF").0);
        assert_eq!(q("8 MHz"), (8e6, "Hz"));
        assert_eq!(q("2 ms"), (0.002, "s"));
        assert_eq!(q("5 m"), (5.0, "m"));
        assert_eq!(q("5 mm").1, "m");
    }

    #[test]
    fn what_is_not_read_is_none() {
        for text in [
            "",
            " ",
            "V",
            "3.3 volts",
            "3.3 X",
            "3.3 Vv",
            "1.2.3 V",
            "1,2,3 V",
            "1.2,3 V",
            "--5 V",
            "5-3 V",
            "3.3 V extra",
            "1e3 V",
            "NaN",
            "inf V",
            "3.3 qV",
            "3..3",
            ",",
            ".",
            "-",
            "+ 5 V",
            "5 V.",
        ] {
            assert!(parse(text).is_none(), "{text:?}");
        }
        // a prefix with a base unit is read, and the spaces around the text are not part of it
        assert_eq!(q("3.3 kV"), (3300.0, "V"));
        assert_eq!(q("3.3 pA ").1, "A");
    }

    #[test]
    fn a_comma_that_may_be_a_thousands_separator_is_not_read() {
        assert!(parse("1,000 V").is_none());
        assert!(parse("12,345 ohm").is_none());
        assert!(parse("123,456 ohm").is_none());
        // four digits before it, or other than three after it: a decimal comma
        assert_eq!(q("1234,567 V"), (1234.567, "V"));
        assert_eq!(q("1,5 V"), (1.5, "V"));
        assert_eq!(q("1,25 V"), (1.25, "V"));
        assert_eq!(q("0,001 V"), (0.001, "V"));
    }

    #[test]
    fn a_point_that_may_be_a_thousands_separator_is_not_read() {
        assert!(parse("4.700 ohm").is_none());
        assert!(!same("4.700 ohm", "4.7 ohm"));
        assert_eq!(distinct(&["4.700 ohm", "4.7 ohm"], true).len(), 2);
        assert_eq!(q("0.001 V"), (0.001, "V"));
        assert_eq!(q("1234.567 V"), (1234.567, "V"));
    }

    #[test]
    fn the_same_value_written_in_other_ways_is_the_same() {
        assert!(same("3.3 V", "3,3 V"));
        assert!(same("3.3 V", "3.30 V"));
        assert!(same("3.3 V", "3300 mV"));
        assert!(same("0.0033 kV", "3.3 V"));
        assert!(same("4.7 kohm", "4700 ohm"));
        assert!(same("4.7 k\u{3a9}", "4700 \u{2126}"));
        assert!(same("100 nF", "0.1 uF"));
        assert!(same("1 MHz", "1000 kHz"));
        assert!(same("5", "5.0"));
        assert!(same(" 3.3 V ", "3.3 V"));
    }

    #[test]
    fn different_values_and_different_units_are_never_the_same() {
        assert!(!same("3.3 V", "5 V"));
        assert!(!same("3.3 V", "3.30001 V"));
        assert!(!same("3.3 V", "3.3 A"));
        assert!(!same("3.3 V", "3.3"));
        assert!(!same("1 m", "1 mm"));
        assert!(!same("0 V", "1e-12 V"));
        // a value that is not read is the same only as the very same text
        assert!(same("typ. 3.3", "typ. 3.3"));
        assert!(!same("typ. 3.3", "typ. 3,3"));
        assert!(!same("3.3 V", "about 3.3 V"));
        assert!(!same("1,000 V", "1.000 V"));
    }

    #[test]
    fn zero_and_negative_zero_and_signs_agree() {
        assert!(same("0 V", "0.0 mV"));
        assert!(same("0 V", "-0 V"));
        assert!(same("-3.3 V", "-3300 mV"));
        assert!(!same("-3.3 V", "3.3 V"));
    }

    #[test]
    fn distinct_without_the_numeric_reading_is_the_sorted_list_of_texts() {
        let v = ["3.6 V", "5.5 V", " 3.6 V", "3,6 V"];
        assert_eq!(distinct(&v, false), vec!["3,6 V", "3.6 V", "5.5 V"]);
        assert!(distinct(&[], false).is_empty());
    }

    #[test]
    fn distinct_with_the_numeric_reading_counts_one_value_once() {
        let v = ["3.6 V", "5.5 V", "3600 mV", "3,6 V", "5.50 V"];
        let d = distinct(&v, true);
        assert_eq!(d.len(), 2, "{d:?}");
        assert_eq!(d, vec!["3,6 V", "5.5 V"]);
        // the same answer whatever the order they come in
        let mut reversed = v;
        reversed.reverse();
        assert_eq!(distinct(&reversed, true), d);
        // texts that are not read stay apart
        assert_eq!(distinct(&["typ", "max", "typ"], true), vec!["max", "typ"]);
    }

    #[test]
    fn the_same_number_in_another_prefix_is_found_by_a_seeded_campaign() {
        // fixed seed: a failure can be repeated
        let mut state = 0xDEAD_BEEF_0BAD_F00Du64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let units = [
            ("V", "mV", 1000.0),
            ("ohm", "kohm", 0.001),
            ("F", "uF", 1e6),
            ("Hz", "MHz", 1e-6),
        ];
        for round in 0..300 {
            let (base, other, factor) = units[(next() % 4) as usize];
            let whole = 1 + next() % 999;
            let hundredths = next() % 100;
            let v = whole as f64 + hundredths as f64 / 100.0;
            let a = format!("{v} {base}");
            let b = format!("{} {other}", v * factor);
            assert!(same(&a, &b), "round {round}: {a} / {b}");
            // a different number is different
            let c = format!("{} {other}", v * factor * 1.01);
            assert!(!same(&a, &c), "round {round}: {a} / {c}");
        }
    }

    #[test]
    fn hostile_text_never_panics_and_is_not_read_as_a_value() {
        let long = "9".repeat(10_000);
        // a number too large for a float is infinite, so it is not read
        assert!(parse(&format!("{long} V")).is_none());
        let huge = "9".repeat(400);
        assert!(parse(&format!("{huge} V")).is_none());
        for text in [
            "\u{0}",
            "\u{feff}3 V",
            "3 V\n",
            "3\n V",
            "\u{202e}3 V",
            "3\u{301} V",
        ] {
            let _ = parse(text);
        }
        assert!(parse("3 V\n").is_some());
        assert!(parse("3\n V").is_none());
    }
}
