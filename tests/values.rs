// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - tests/values.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The conflict of two sources that wrote the same value in two ways, with the setting off (the default) and on.

use eh3d_component_intelligence::config::Config;
use eh3d_component_intelligence::database::Database;
use eh3d_component_intelligence::Code;

fn database(values: &[&str]) -> Database {
    let observations: Vec<String> = values
        .iter()
        .map(|v| {
            format!(
                r#"{{"value":"{v}","method":"transcribed","source":"data sheet","page":"3","revision":"B","consulted":"on the day"}}"#
            )
        })
        .collect();
    let text = format!(
        r#"{{"components":[{{"manufacturer":"Acme","part_number":"X1","status":"draft","origin":{{"kind":"manual"}},"licence":"own notes","fields":{{"vcc_max":[{}]}}}}]}}"#,
        observations.join(",")
    );
    Database::from_json(&text, &Config::default()).unwrap()
}

fn conflicts(values: &[&str], numerically: bool) -> usize {
    let config = Config {
        compare_values_numerically: numerically,
        ..Config::default()
    };
    database(values)
        .check(&config)
        .iter()
        .filter(|f| f.code == Code::Conflict)
        .count()
}

#[test]
fn by_default_the_text_is_compared_as_written() {
    assert!(!Config::default().compare_values_numerically);
    assert_eq!(conflicts(&["3.3 V", "3,3 V"], false), 1);
    assert_eq!(conflicts(&["3.3 V", "3300 mV"], false), 1);
    assert_eq!(conflicts(&["3.3 V", " 3.3 V"], false), 0);
}

#[test]
fn with_the_setting_on_the_same_value_in_other_words_is_not_a_conflict() {
    assert_eq!(conflicts(&["3.3 V", "3,3 V"], true), 0);
    assert_eq!(conflicts(&["3.3 V", "3300 mV", "3.30 V"], true), 0);
    assert_eq!(conflicts(&["4.7 kohm", "4700 ohm"], true), 0);
}

#[test]
fn with_the_setting_on_a_real_disagreement_is_still_a_conflict() {
    assert_eq!(conflicts(&["3.3 V", "5 V"], true), 1);
    assert_eq!(conflicts(&["3.3 V", "3.3 A"], true), 1);
    assert_eq!(conflicts(&["3.3 V", "3.30001 V"], true), 1);
    // a value that is not read is only the same as its own text
    assert_eq!(conflicts(&["typ 3.3", "typ 3,3"], true), 1);
    assert_eq!(conflicts(&["1,000 V", "1.000 V"], true), 1);
}

#[test]
fn the_message_of_the_conflict_lists_each_different_value_once() {
    let config = Config {
        compare_values_numerically: true,
        ..Config::default()
    };
    let found = database(&["3.6 V", "3600 mV", "5.5 V"]).check(&config);
    let conflict = found.iter().find(|f| f.code == Code::Conflict).unwrap();
    assert!(conflict.message.contains("3.6 V") && conflict.message.contains("5.5 V"));
    assert!(
        !conflict.message.contains("3600 mV"),
        "{}",
        conflict.message
    );
}

#[test]
fn the_setting_is_read_from_the_settings_file() {
    let c = Config::parse("compare_values_numerically = on\n").unwrap();
    assert!(c.compare_values_numerically);
    assert!(Config::parse("compare_values_numerically = maybe\n").is_err());
}
