// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - src/database.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The database: components, the observations of each field with their provenance, and the checks that find what is wrong.

use crate::config::Config;
use crate::error::CintError;
use crate::Code;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// How a value was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    /// Taken out of a document by a program.
    Extracted,
    /// Typed in by a person from a document.
    Transcribed,
    /// Concluded from other values; never read from a document.
    Inferred,
    /// Checked against the data sheet by a person.
    Verified,
    /// Measured on a real part.
    Measured,
}

/// One value of one field, with where it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// The value, as text with its unit (`3.3 V`).
    pub value: String,
    /// How it was obtained.
    pub method: Method,
    /// The document or other source. Empty means nobody said: that is a finding.
    #[serde(default)]
    pub source: String,
    /// The page of the source.
    #[serde(default)]
    pub page: Option<String>,
    /// The table of the source.
    #[serde(default)]
    pub table: Option<String>,
    /// The revision of the source.
    #[serde(default)]
    pub revision: Option<String>,
    /// The date the source was consulted, as the person wrote it.
    #[serde(default)]
    pub consulted: Option<String>,
}

/// Whether a record was made by hand or imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OriginKind {
    /// Filled by hand.
    Manual,
    /// Imported from a file.
    Import,
}

/// Where a record came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    /// Manual or import.
    pub kind: OriginKind,
    /// The file or person it came from (required for an import).
    #[serde(default)]
    pub source: String,
}

/// How far a record is trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Not reviewed completely.
    #[default]
    Draft,
    /// A person reviewed all of it.
    Verified,
}

/// Whether a link names a symbol or a footprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkKind {
    /// A symbol of a schematic library.
    Symbol,
    /// A footprint of a board library.
    Footprint,
}

impl LinkKind {
    /// The word of the kind.
    pub fn word(self) -> &'static str {
        match self {
            LinkKind::Symbol => "symbol",
            LinkKind::Footprint => "footprint",
        }
    }
}

/// A symbol or a footprint of an existing library that a component uses (see `links`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    /// Symbol or footprint.
    pub kind: LinkKind,
    /// The path of the library file, as the index of the libraries writes it.
    pub library: String,
    /// The name of the symbol or the footprint.
    pub name: String,
    /// The hash of its content when the link was made; empty when none was recorded.
    #[serde(default)]
    pub sha256: String,
    /// A person compared it with the data sheet. No command sets it.
    #[serde(default)]
    pub verified: bool,
}

/// One component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    /// The manufacturer, as written on the data sheet.
    pub manufacturer: String,
    /// The exact part number.
    pub part_number: String,
    /// The confidence state.
    #[serde(default)]
    pub status: Status,
    /// The fields still to review.
    #[serde(default)]
    pub pending: Vec<String>,
    /// Where the record came from.
    #[serde(default)]
    pub origin: Option<Origin>,
    /// The licence under which the data may be redistributed, as written by the person who reviewed it.
    #[serde(default)]
    pub licence: Option<String>,
    /// The reference designators of the design that use this part (`R1`, `C3`), kept in order and without repeats by the importer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<String>,
    /// The symbols and footprints of the libraries that the part uses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    /// The observations of each field, by field name.
    #[serde(default, deserialize_with = "unique_map")]
    pub fields: BTreeMap<String, Vec<Observation>>,
}

impl Component {
    /// The identity: manufacturer and part number, trimmed and in lower case.
    pub fn identity(&self) -> (String, String) {
        (
            self.manufacturer.trim().to_lowercase(),
            self.part_number.trim().to_lowercase(),
        )
    }
}

/// A JSON object read as a map that refuses a key written twice: without this the last one would silently take the place of the others.
fn unique_map<'de, D, V>(deserializer: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct Unique<V>(std::marker::PhantomData<V>);
    impl<'de, V: Deserialize<'de>> serde::de::Visitor<'de> for Unique<V> {
        type Value = BTreeMap<String, V>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, V>()? {
                if out.contains_key(&key) {
                    return Err(serde::de::Error::custom(format!(
                        "the key `{key}` is written twice"
                    )));
                }
                out.insert(key, value);
            }
            Ok(out)
        }
    }
    deserializer.deserialize_map(Unique(std::marker::PhantomData))
}

/// Something wrong in the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The code.
    pub code: Code,
    /// The manufacturer of the record.
    pub manufacturer: String,
    /// The part number of the record.
    pub part_number: String,
    /// The field it is about, when it is about one.
    pub field: Option<String>,
    /// What is wrong, in English.
    pub message: String,
}

/// The finding of a record marked `verified` that holds no value at all.
const VERIFIED_WITHOUT_DATA: &str =
    "marked verified but the record holds no data: there is no value a person could have checked";

/// The format of the database file this program writes and reads.
pub const FORMAT: u32 = 1;

/// What the word put in place of the name of a private file or library is.
pub const WITHHELD: &str = "withheld";

/// The database.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Database {
    /// The components.
    pub components: Vec<Component>,
}

/// The file as it is written: the number of its format first.
#[derive(Serialize)]
struct Written<'a> {
    format: u32,
    components: &'a [Component],
}

/// The file as it is read. A file written before the format had a number has none.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Read {
    #[serde(default, rename = "format")]
    _format: Option<u32>,
    components: Vec<Component>,
}

/// Only the number of the format, whatever else the file holds: a newer file is named as newer, not as wrong.
#[derive(Deserialize)]
struct Probe {
    #[serde(default)]
    format: Option<serde_json::Value>,
}

impl Database {
    /// Read a database from JSON, within the bounds of the configuration.
    pub fn from_json(text: &str, config: &Config) -> Result<Database, CintError> {
        // an editor may save the file with a byte order mark, which is not part of the JSON
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.len() as u64 > config.max_database_bytes {
            return Err(CintError::TooLarge {
                what: "database bytes",
            });
        }
        // a JSON array would be read as a list of the fields in order, so only an object is a database
        if !text.trim_start().starts_with('{') {
            return Err(CintError::BadJson("a JSON object was expected".into()));
        }
        if let Ok(Probe {
            format: Some(found),
        }) = serde_json::from_str::<Probe>(text)
        {
            if found.as_u64() != Some(u64::from(FORMAT)) {
                return Err(CintError::BadJson(format!(
                    "the database has format {found}; this program reads format {FORMAT}"
                )));
            }
        }
        let read: Read =
            serde_json::from_str(text).map_err(|e| CintError::BadJson(e.to_string()))?;
        let db = Database {
            components: read.components,
        };
        if db.components.len() > config.max_components {
            return Err(CintError::TooLarge { what: "components" });
        }
        if db
            .components
            .iter()
            .any(|c| c.fields.values().any(|o| o.len() > config.max_observations))
        {
            return Err(CintError::TooLarge {
                what: "observations of a field",
            });
        }
        Ok(db)
    }

    /// The database as JSON (the order of the components is kept; the fields are sorted by name).
    pub fn to_json(&self) -> Result<String, CintError> {
        serde_json::to_string_pretty(&Written {
            format: FORMAT,
            components: &self.components,
        })
        .map_err(|e| CintError::BadJson(e.to_string()))
    }

    /// The canonical form of the database for a file: components sorted by identity, references sorted, fields sorted by name, two-space
    /// indentation and one final line feed. The same content always gives the same text, so the file can be compared and kept under version control.
    pub fn to_canonical_json(&self) -> Result<String, CintError> {
        let mut sorted = self.clone();
        for c in &mut sorted.components {
            c.references.sort();
            c.links.sort_by(|a, b| {
                (a.kind, &a.library, &a.name, &a.sha256, a.verified)
                    .cmp(&(b.kind, &b.library, &b.name, &b.sha256, b.verified))
            });
            for list in c.fields.values_mut() {
                // the rest of the observation breaks a tie, so that the order of the input never shows
                list.sort_by(|a, b| {
                    (&a.value, &a.source)
                        .cmp(&(&b.value, &b.source))
                        .then_with(|| format!("{a:?}").cmp(&format!("{b:?}")))
                });
            }
        }
        sorted.components.sort_by(|a, b| {
            (a.identity(), &a.manufacturer, &a.part_number)
                .cmp(&(b.identity(), &b.manufacturer, &b.part_number))
                .then_with(|| format!("{a:?}").cmp(&format!("{b:?}")))
        });
        let mut text = sorted.to_json()?;
        text.push('\n');
        Ok(text)
    }

    /// Find a component by manufacturer and part number (letter case and surrounding spaces do not matter).
    pub fn find(&self, manufacturer: &str, part_number: &str) -> Option<&Component> {
        let wanted = (
            manufacturer.trim().to_lowercase(),
            part_number.trim().to_lowercase(),
        );
        self.components.iter().find(|c| c.identity() == wanted)
    }

    /// Every finding, in a fixed order (manufacturer, part number, code, field).
    pub fn check(&self, config: &Config) -> Vec<Finding> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for c in &self.components {
            let mut spelled = BTreeSet::new();
            let at = |code, field: Option<&str>, message: String| Finding {
                code,
                manufacturer: c.manufacturer.clone(),
                part_number: c.part_number.clone(),
                field: field.map(str::to_string),
                message,
            };
            if c.manufacturer.trim().is_empty() || c.part_number.trim().is_empty() {
                out.push(at(
                    Code::BadRecord,
                    None,
                    "the manufacturer and the part number must not be empty".into(),
                ));
            } else if !seen.insert(c.identity()) {
                out.push(at(
                    Code::DuplicateIdentity,
                    None,
                    "another record has the same manufacturer and part number".into(),
                ));
            }
            match &c.origin {
                None => out.push(at(
                    Code::NoOrigin,
                    None,
                    "the record does not say whether it was made by hand or imported".into(),
                )),
                Some(o) if o.kind == OriginKind::Import && o.source.trim().is_empty() => {
                    out.push(at(
                        Code::NoOrigin,
                        None,
                        "an import must say what it was imported from".into(),
                    ))
                }
                _ => {}
            }
            if c.licence.as_deref().is_none_or(|l| l.trim().is_empty()) {
                out.push(at(
                    Code::NoLicence,
                    None,
                    "the licence of the data is not recorded".into(),
                ));
            }
            let mut blocked = !c.pending.is_empty();
            let no_data = c
                .fields
                .values()
                .flatten()
                .all(|o| o.value.trim().is_empty());
            for (name, observations) in &c.fields {
                // two names for one field would keep their values from being compared
                if !spelled.insert(name.trim().to_lowercase()) {
                    out.push(at(
                        Code::BadRecord,
                        Some(name),
                        "another field has the same name but for letter case or spaces".into(),
                    ));
                    blocked = true;
                }
                // a record that holds no data at all is told once, further down
                if !no_data && observations.iter().any(|o| o.value.trim().is_empty()) {
                    out.push(at(
                        Code::BadRecord,
                        Some(name),
                        "an observation has no value".into(),
                    ));
                    blocked = true;
                }
                if name.trim().is_empty() || observations.is_empty() {
                    out.push(at(
                        Code::BadRecord,
                        Some(name),
                        "a field needs a name and at least one observation".into(),
                    ));
                    blocked = true;
                    continue;
                }
                for o in observations {
                    if o.source.trim().is_empty() {
                        out.push(at(
                            Code::NoProvenance,
                            Some(name),
                            "an observation has no source".into(),
                        ));
                        blocked = true;
                    }
                    if config.inferred_blocks_verified && o.method == Method::Inferred {
                        blocked = true;
                    }
                }
                let texts: Vec<&str> = observations.iter().map(|o| o.value.as_str()).collect();
                let list = crate::value::distinct(&texts, config.compare_values_numerically);
                if list.len() > 1 {
                    out.push(at(
                        Code::Conflict,
                        Some(name),
                        format!("the sources disagree: {}", list.join(" | ")),
                    ));
                    blocked = true;
                }
            }
            let mut named = BTreeSet::new();
            for link in &c.links {
                if link.library.trim().is_empty() || link.name.trim().is_empty() {
                    out.push(at(
                        Code::BadRecord,
                        Some("links"),
                        "a link needs a library and a name".into(),
                    ));
                    blocked = true;
                } else if !named.insert((link.kind, &link.library, &link.name)) {
                    out.push(at(
                        Code::BadRecord,
                        Some("links"),
                        format!(
                            "the {} {} of {} is linked twice",
                            link.kind.word(),
                            link.name,
                            link.library
                        ),
                    ));
                    blocked = true;
                }
                // a symbol or a footprint that nobody compared with the data sheet is pending
                if !link.verified {
                    blocked = true;
                }
            }
            if c.status == Status::Verified && no_data {
                out.push(at(
                    Code::VerifiedWithPending,
                    None,
                    VERIFIED_WITHOUT_DATA.into(),
                ));
            } else if c.status == Status::Verified && blocked {
                out.push(at(
                    Code::VerifiedWithPending,
                    None,
                    "marked verified while something is pending, in conflict, inferred, without a source or with a link that is not verified".into(),
                ));
            }
        }
        out.sort_by(|a, b| {
            (&a.manufacturer, &a.part_number, a.code, &a.field).cmp(&(
                &b.manufacturer,
                &b.part_number,
                b.code,
                &b.field,
            ))
        });
        out
    }

    /// The database as JSON for redistribution. A record marked `verified` that something contradicts (no data, a pending field, a conflict, an
    /// inferred value, no source, an unverified link) refuses the whole export, and so does, with `require_licence_for_export`, a record without a
    /// licence; the findings say which. With `export_unproven_as_draft` such a verified record goes out as a draft instead. What tells about the
    /// design (references, links, names of the imported files) is left out unless `export_keeps_design` asks for it.
    pub fn export(&self, config: &Config) -> Result<String, Vec<Finding>> {
        let (unproven, refused): (Vec<Finding>, Vec<Finding>) = self
            .check(config)
            .into_iter()
            .filter(|f| {
                f.code == Code::VerifiedWithPending
                    || (config.require_licence_for_export && f.code == Code::NoLicence)
            })
            .partition(|f| config.export_unproven_as_draft && f.code == Code::VerifiedWithPending);
        if !refused.is_empty() {
            return Err(refused);
        }
        let mut shared = self.clone();
        for c in &mut shared.components {
            if unproven
                .iter()
                .any(|f| f.manufacturer == c.manufacturer && f.part_number == c.part_number)
            {
                c.status = Status::Draft;
            }
        }
        if !config.export_keeps_design {
            shared.withhold_design();
        }
        shared.to_json().map_err(|_| Vec::new())
    }

    /// Takes out what belongs to the design and not to the parts: the references, the links to libraries and the names of imported files.
    fn withhold_design(&mut self) {
        let files: BTreeSet<String> = self
            .components
            .iter()
            .filter_map(|c| c.origin.as_ref())
            .filter(|o| o.kind == OriginKind::Import && !o.source.trim().is_empty())
            .map(|o| o.source.clone())
            .collect();
        let private = |source: &str| {
            files.contains(source) || source.trim().to_ascii_lowercase().ends_with(".csv")
        };
        for c in &mut self.components {
            c.references.clear();
            c.links.clear();
            if let Some(o) = &mut c.origin {
                if private(&o.source) {
                    o.source = WITHHELD.into();
                }
            }
            for o in c.fields.values_mut().flatten() {
                if private(&o.source) {
                    o.source = WITHHELD.into();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(value: &str, method: Method, source: &str) -> Observation {
        Observation {
            value: value.into(),
            method,
            source: source.into(),
            page: Some("3".into()),
            table: None,
            revision: Some("B".into()),
            consulted: Some("on the day it was typed".into()),
        }
    }

    fn component(part: &str) -> Component {
        let mut fields = BTreeMap::new();
        fields.insert(
            "vcc_max".to_string(),
            vec![obs("3.6 V", Method::Transcribed, "data sheet")],
        );
        Component {
            manufacturer: "Acme".into(),
            part_number: part.into(),
            status: Status::Draft,
            pending: vec![],
            origin: Some(Origin {
                kind: OriginKind::Manual,
                source: String::new(),
            }),
            licence: Some("own notes".into()),
            references: vec![],
            links: vec![],
            fields,
        }
    }

    fn codes(db: &Database) -> Vec<Code> {
        db.check(&Config::default())
            .iter()
            .map(|f| f.code)
            .collect()
    }

    #[test]
    fn a_clean_record_has_no_findings() {
        let db = Database {
            components: vec![component("X1")],
        };
        assert!(codes(&db).is_empty());
    }

    #[test]
    fn the_same_identity_twice_is_found_whatever_the_letter_case() {
        let mut b = component("x1");
        b.manufacturer = " ACME ".into();
        let db = Database {
            components: vec![component("X1"), b],
        };
        assert_eq!(codes(&db), vec![Code::DuplicateIdentity]);
        assert!(db.find("acme", "X1").is_some() && db.find("acme", "nope").is_none());
    }

    #[test]
    fn a_field_without_a_source_is_flagged() {
        let mut c = component("X1");
        c.fields.get_mut("vcc_max").unwrap()[0].source = "  ".into();
        assert_eq!(
            codes(&Database {
                components: vec![c]
            }),
            vec![Code::NoProvenance]
        );
    }

    #[test]
    fn two_sources_that_disagree_show_both_values() {
        let mut c = component("X1");
        c.fields
            .get_mut("vcc_max")
            .unwrap()
            .push(obs("5.5 V", Method::Extracted, "other sheet"));
        let db = Database {
            components: vec![c],
        };
        let f = db.check(&Config::default());
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, Code::Conflict);
        assert!(f[0].message.contains("3.6 V") && f[0].message.contains("5.5 V"));
    }

    #[test]
    fn a_record_with_pending_fields_is_never_verified() {
        let mut c = component("X1");
        c.status = Status::Verified;
        c.pending = vec!["footprint".into()];
        assert_eq!(
            codes(&Database {
                components: vec![c.clone()]
            }),
            vec![Code::VerifiedWithPending]
        );
        c.pending.clear();
        assert!(codes(&Database {
            components: vec![c.clone()]
        })
        .is_empty());
        // an inferred value blocks it by default, and not when the setting is off
        c.fields.insert(
            "rth".into(),
            vec![obs("40 K/W", Method::Inferred, "estimate")],
        );
        let db = Database {
            components: vec![c],
        };
        assert_eq!(codes(&db), vec![Code::VerifiedWithPending]);
        let relaxed = Config {
            inferred_blocks_verified: false,
            ..Config::default()
        };
        assert!(db.check(&relaxed).is_empty());
    }

    #[test]
    fn an_import_must_say_what_it_came_from_and_a_record_needs_an_origin() {
        let mut c = component("X1");
        c.origin = Some(Origin {
            kind: OriginKind::Import,
            source: String::new(),
        });
        let mut d = component("X2");
        d.origin = None;
        let db = Database {
            components: vec![c, d],
        };
        assert_eq!(codes(&db), vec![Code::NoOrigin, Code::NoOrigin]);
    }

    #[test]
    fn data_without_a_licence_is_not_exported() {
        let mut c = component("X1");
        c.licence = None;
        let db = Database {
            components: vec![component("X0"), c],
        };
        let refused = db.export(&Config::default()).unwrap_err();
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].part_number, "X1");
        let open = Config {
            require_licence_for_export: false,
            ..Config::default()
        };
        assert!(db.export(&open).is_ok());
        let ok = Database {
            components: vec![component("X0")],
        };
        let text = ok.export(&Config::default()).unwrap();
        assert_eq!(Database::from_json(&text, &Config::default()).unwrap(), ok);
    }

    #[test]
    fn an_export_leaves_out_what_tells_about_the_design_unless_it_is_asked_for() {
        let mut c = component("X1");
        c.references = vec!["R17".into()];
        c.origin = Some(Origin {
            kind: OriginKind::Import,
            source: "secret-board.csv".into(),
        });
        c.fields.get_mut("vcc_max").unwrap()[0].source = "secret-board.csv".into();
        let db = Database {
            components: vec![c],
        };
        let text = db.export(&Config::default()).unwrap();
        assert!(
            !text.contains("R17") && !text.contains("secret-board"),
            "{text}"
        );
        assert!(Database::from_json(&text, &Config::default())
            .unwrap()
            .check(&Config::default())
            .is_empty());
        let keep = Config {
            export_keeps_design: true,
            ..Config::default()
        };
        assert_eq!(db.export(&keep).unwrap(), db.to_json().unwrap());
    }

    #[test]
    fn an_unproven_record_goes_out_as_a_draft_when_the_settings_say_so() {
        let mut c = component("X1");
        c.status = Status::Verified;
        c.pending = vec!["footprint".into()];
        let db = Database {
            components: vec![c],
        };
        assert!(db.export(&Config::default()).is_err());
        let relaxed = Config {
            export_unproven_as_draft: true,
            ..Config::default()
        };
        let out = Database::from_json(&db.export(&relaxed).unwrap(), &relaxed).unwrap();
        assert_eq!(out.components[0].status, Status::Draft);
    }

    #[test]
    fn the_file_says_its_format_and_a_newer_one_is_named_as_newer() {
        let config = Config::default();
        let text = Database::default().to_json().unwrap();
        assert!(text.contains("\"format\": 1"), "{text}");
        assert!(Database::from_json(r#"{"components":[]}"#, &config).is_ok());
        match Database::from_json(r#"{"format":2,"components":[],"added_later":1}"#, &config) {
            Err(CintError::BadJson(message)) => {
                assert!(message.contains("has format 2"), "{message}")
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_verified_record_in_conflict_is_not_exported() {
        let mut c = component("X1");
        c.status = Status::Verified;
        c.fields
            .get_mut("vcc_max")
            .unwrap()
            .push(obs("5.5 V", Method::Extracted, "other sheet"));
        let refused = Database {
            components: vec![c],
        }
        .export(&Config::default())
        .unwrap_err();
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].code, Code::VerifiedWithPending);
    }

    #[test]
    fn an_empty_value_and_a_second_spelling_of_a_field_are_told() {
        let mut c = component("X1");
        c.fields.insert(
            "VCC_Max".into(),
            vec![obs("50 V", Method::Transcribed, "x")],
        );
        c.fields
            .insert("case".into(), vec![obs(" ", Method::Transcribed, "x")]);
        let db = Database {
            components: vec![c],
        };
        assert_eq!(codes(&db), vec![Code::BadRecord, Code::BadRecord]);
    }

    #[test]
    fn bad_records_and_bad_json_are_refused_without_panicking() {
        let mut c = component("");
        c.fields.insert("empty".into(), vec![]);
        let f = Database {
            components: vec![c],
        }
        .check(&Config::default());
        assert_eq!(f.iter().filter(|f| f.code == Code::BadRecord).count(), 2);
        let config = Config::default();
        for text in [
            "",
            "[]",
            "{\"components\":[{\"manufacturer\":1}]}",
            "{\"components\":3}",
        ] {
            assert!(matches!(
                Database::from_json(text, &config),
                Err(CintError::BadJson(_))
            ));
        }
        let small = Config {
            max_database_bytes: 3,
            ..Config::default()
        };
        assert!(matches!(
            Database::from_json("{\"components\":[]}", &small),
            Err(CintError::TooLarge { .. })
        ));
        let few = Config {
            max_observations: 1,
            ..Config::default()
        };
        let mut c = component("X1");
        c.fields
            .get_mut("vcc_max")
            .unwrap()
            .push(obs("3.6 V", Method::Measured, "bench"));
        let text = Database {
            components: vec![c],
        }
        .to_json()
        .unwrap();
        assert!(matches!(
            Database::from_json(&text, &few),
            Err(CintError::TooLarge { .. })
        ));
    }

    #[test]
    fn findings_come_in_a_fixed_order() {
        let mut a = component("B");
        a.licence = None;
        let mut b = component("A");
        b.licence = None;
        let db = Database {
            components: vec![a, b],
        };
        let parts: Vec<String> = db
            .check(&Config::default())
            .into_iter()
            .map(|f| f.part_number)
            .collect();
        assert_eq!(parts, vec!["A", "B"]);
    }

    #[test]
    fn a_field_written_twice_is_refused_so_that_a_disagreement_cannot_disappear() {
        let text = r#"{"components":[{"manufacturer":"A","part_number":"B","fields":{
            "vcc":[{"value":"3.3 V","method":"transcribed"}],
            "vcc":[{"value":"5 V","method":"transcribed"}]}}]}"#;
        match Database::from_json(text, &Config::default()) {
            Err(CintError::BadJson(message)) => {
                assert!(
                    message.contains("vcc") && message.contains("twice"),
                    "{message}"
                )
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_json_array_is_not_a_database() {
        for text in ["[[]]", " [[]]"] {
            assert!(
                matches!(
                    Database::from_json(text, &Config::default()),
                    Err(CintError::BadJson(_))
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn a_database_saved_with_a_byte_order_mark_is_read_and_a_second_mark_is_not() {
        let config = Config::default();
        let text = Database::default().to_canonical_json().unwrap();
        let with_mark = format!("\u{feff}{text}");
        assert_eq!(
            Database::from_json(&with_mark, &config).unwrap(),
            Database::default()
        );
        assert!(matches!(
            Database::from_json(&format!("\u{feff}{with_mark}"), &config),
            Err(CintError::BadJson(_))
        ));
        assert!(matches!(
            Database::from_json("\u{feff}", &config),
            Err(CintError::BadJson(_))
        ));
    }

    #[test]
    fn the_canonical_text_does_not_depend_on_the_order_of_equal_observations_or_records() {
        let mut one = component("X1");
        let list = one.fields.get_mut("vcc_max").unwrap();
        let mut other = list[0].clone();
        other.method = Method::Measured;
        list.push(other);
        let mut third = list[0].clone();
        third.page = Some("9".into());
        list.push(third);
        let mut twin = component("X1");
        twin.licence = Some("another".into());
        let a = Database {
            components: vec![one.clone(), twin.clone()],
        };
        one.fields.get_mut("vcc_max").unwrap().reverse();
        let b = Database {
            components: vec![twin, one],
        };
        assert_eq!(
            a.to_canonical_json().unwrap(),
            b.to_canonical_json().unwrap()
        );
    }

    #[test]
    fn the_canonical_text_read_again_is_the_same_text() {
        let db = Database {
            components: vec![component("b"), component("A"), component("a")],
        };
        let text = db.to_canonical_json().unwrap();
        let again = Database::from_json(&text, &Config::default()).unwrap();
        assert_eq!(again.to_canonical_json().unwrap(), text);
    }

    #[test]
    fn a_database_cut_at_any_place_is_an_error_and_never_a_panic() {
        let mut part = component("X\u{e9}");
        part.references = vec!["R1".into()];
        let text = Database {
            components: vec![part],
        }
        .to_json()
        .unwrap();
        for end in (0..text.len()).filter(|i| text.is_char_boundary(*i)) {
            assert!(
                matches!(
                    Database::from_json(&text[..end], &Config::default()),
                    Err(CintError::BadJson(_))
                ),
                "cut at {end}"
            );
        }
    }
}
