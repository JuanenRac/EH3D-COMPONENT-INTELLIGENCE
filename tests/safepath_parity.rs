// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - tests/safepath_parity.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rule for a reserved name is the one of the suite (`eh3d-safepath`). This file keeps the rule that the store had of its own
//! before and shows that the shared one refuses every name that it refused.

use eh3d_component_intelligence::store::is_reserved_name;

mod legacy {
    /// Whether a file name is one of the device names of Windows, with or without an extension (`NUL`, `com1.json`, `Aux.txt`). Such a name
    /// would send the data to a device there, and the project files travel between systems, so it is refused everywhere.
    pub fn legacy_is_reserved_name(name: &str) -> bool {
        let stem = name
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end_matches([' ', '\t'])
            .to_ascii_uppercase();
        match stem.as_str() {
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" => true,
            _ => {
                let bytes = stem.as_bytes();
                bytes.len() == 4
                    && (stem.starts_with("COM") || stem.starts_with("LPT"))
                    && (b'1'..=b'9').contains(&bytes[3])
            }
        }
    }
}

fn corpus() -> Vec<String> {
    let mut corpus: Vec<String> = [
        "",
        "a",
        "nul",
        "NUL",
        "nul.txt",
        "Nul.tar.gz",
        "nul .json",
        "nul\t.json",
        "nul \t.json",
        "CON",
        "con.x",
        "prn",
        "aux.c",
        "CONIN$",
        "conout$.x",
        "com1",
        "COM9.txt",
        "lpt1",
        "LPT9",
        "com0",
        "com10",
        "lpt0",
        "lpt",
        "com",
        "console",
        "null",
        "nullable",
        "a.nul",
        ".nul",
        "xnul",
        "parts.json",
        "nu.json",
        "com1x",
        "COM1.",
        "nul.",
        "nul ",
        " nul",
        "\tnul",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for stem in [
        "nul", "con", "prn", "aux", "com", "lpt", "conin$", "conout$",
    ] {
        for digit in ["", "0", "1", "5", "9", "10"] {
            for tail in ["", ".json", " .json", "\t", ".a.b", " "] {
                corpus.push(format!("{stem}{digit}{tail}"));
                corpus.push(format!("{}{digit}{tail}", stem.to_uppercase()));
            }
        }
    }
    corpus
}

#[test]
fn the_shared_rule_refuses_every_name_that_the_old_rule_refused() {
    for name in corpus() {
        if legacy::legacy_is_reserved_name(&name) {
            assert!(is_reserved_name(&name), "the old rule refused {name:?}");
        }
    }
}

#[test]
fn the_shared_rule_refuses_the_superscript_digits_too() {
    for name in ["com\u{b9}", "LPT\u{b2}.json", "Com\u{b3} .x"] {
        assert!(!legacy::legacy_is_reserved_name(name), "{name:?}");
        assert!(is_reserved_name(name), "{name:?}");
    }
}
