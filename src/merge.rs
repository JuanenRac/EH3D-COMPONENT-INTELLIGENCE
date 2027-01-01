// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - src/merge.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The merge of an import into a database that already exists. It only adds: a part the database does not have, and on a record that is still a draft
//! the values and the references it did not have. A record a person verified is not changed, no value is replaced and nothing is removed. A record
//! whose licence is not the licence of the import takes nothing, so that data never passes under a licence nobody gave it.

use crate::config::Config;
use crate::database::{Component, Database, Status};
use crate::error::CintError;
use std::collections::{BTreeMap, BTreeSet};

/// What a merge did, each part named by `manufacturer part number`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MergeReport {
    /// The parts the database did not have.
    pub added: Vec<String>,
    /// The draft records that took new values or references.
    pub updated: Vec<String>,
    /// The verified records for which the import says something they do not hold; they were left as they were.
    pub verified_kept: Vec<String>,
    /// The records of another licence for which the import says something they do not hold; they were left as they were.
    pub licence_kept: Vec<String>,
    /// The reference designators that are now listed on more than one part.
    pub shared_references: Vec<String>,
}

fn name(c: &Component) -> String {
    format!("{} {}", c.manufacturer, c.part_number)
}

fn licence(c: &Component) -> String {
    c.licence.as_deref().unwrap_or("").trim().to_lowercase()
}

/// A copy of `old` with what `new` brings and `old` did not have; equal to `old` when it brings nothing.
fn with_additions(old: &Component, new: &Component) -> Component {
    let mut out = old.clone();
    for reference in &new.references {
        // the same letter case rule as the import and as the report of shared references, for every script
        if !out
            .references
            .iter()
            .any(|r| r.to_lowercase() == reference.to_lowercase())
        {
            out.references.push(reference.clone());
        }
    }
    for link in &new.links {
        let known = out
            .links
            .iter()
            .any(|l| l.kind == link.kind && l.library == link.library && l.name == link.name);
        if !known {
            out.links.push(link.clone());
        }
    }
    for (field, observations) in &new.fields {
        for o in observations {
            // the same value from another method or source is another observation: where a value comes from is data too
            let known = out.fields.get(field).is_some_and(|list| {
                list.iter().any(|k| {
                    k.value.trim() == o.value.trim()
                        && k.method == o.method
                        && k.source.trim() == o.source.trim()
                })
            });
            if !known {
                out.fields.entry(field.clone()).or_default().push(o.clone());
            }
        }
    }
    out
}

/// The database after the import is merged into it, and what changed. The database given is not touched: a merge that would pass a limit of the settings
/// gives an error and nothing else.
pub fn merge(
    existing: &Database,
    imported: &Database,
    config: &Config,
) -> Result<(Database, MergeReport), CintError> {
    let mut database = existing.clone();
    let mut report = MergeReport::default();
    let mut index: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (i, c) in database.components.iter().enumerate() {
        index.entry(c.identity()).or_insert(i);
    }
    for new in &imported.components {
        let Some(&i) = index.get(&new.identity()) else {
            report.added.push(name(new));
            index.insert(new.identity(), database.components.len());
            database.components.push(new.clone());
            continue;
        };
        let old = &database.components[i];
        let merged = with_additions(old, new);
        if merged == *old {
            continue;
        }
        if old.status == Status::Verified {
            report.verified_kept.push(name(old));
        } else if licence(old) != licence(new) {
            report.licence_kept.push(name(old));
        } else {
            report.updated.push(name(old));
            database.components[i] = merged;
        }
    }
    if database.components.len() > config.max_components {
        return Err(CintError::TooLarge { what: "components" });
    }
    if database
        .components
        .iter()
        .any(|c| c.fields.values().any(|o| o.len() > config.max_observations))
    {
        return Err(CintError::TooLarge {
            what: "observations of a field",
        });
    }
    let mut owners: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    for c in &database.components {
        for r in &c.references {
            owners
                .entry(r.to_uppercase())
                .or_default()
                .insert(c.identity());
        }
    }
    report.shared_references = owners
        .into_iter()
        .filter(|(_, parts)| parts.len() > 1)
        .map(|(reference, _)| reference)
        .collect();
    Ok((database, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::import_csv;

    const HEADER: &str = "reference,value,package,manufacturer,mpn,datasheet\n";

    fn database(body: &str, config: &Config) -> Database {
        import_csv(format!("{HEADER}{body}").as_bytes(), "bom.csv", config)
            .unwrap()
            .database
    }

    #[test]
    fn an_import_merged_into_a_database_never_overwrites_a_verified_record() {
        let config = Config::default();
        let mut base = database("R1,10k,0603,Acme,A1,\nR2,1k,0603,Acme,B2,\n", &config);
        base.components[0].status = Status::Verified;
        let before = base.clone();
        let new = database(
            "R3,12k,0805,ACME,a1,\nR4,2k,0603,Acme,B2,\nC1,1u,0402,Other,C3,\n",
            &config,
        );
        let (merged, report) = merge(&base, &new, &config).unwrap();
        assert_eq!(base, before, "the database given is not touched");
        assert_eq!(merged.components[0], before.components[0]);
        assert_eq!(report.verified_kept, vec!["Acme A1".to_string()]);
        assert_eq!(report.updated, vec!["Acme B2".to_string()]);
        assert_eq!(report.added, vec!["Other C3".to_string()]);
        // the draft keeps its first value and shows the other one beside it
        let values: Vec<&str> = merged.components[1].fields["value"]
            .iter()
            .map(|o| o.value.as_str())
            .collect();
        assert_eq!(values, vec!["1k", "2k"]);
        assert_eq!(merged.components[1].references, vec!["R2", "R4"]);
        // merging the same import again changes nothing
        let (again, second) = merge(&merged, &new, &config).unwrap();
        assert_eq!(again, merged);
        assert!(second.added.is_empty() && second.updated.is_empty());
    }

    #[test]
    fn a_value_that_was_already_there_keeps_the_new_source_beside_it() {
        let config = Config::default();
        let mut base = database("R1,10k,0603,Acme,A1,\n", &config);
        base.components[0].fields.get_mut("value").unwrap()[0].method =
            crate::database::Method::Inferred;
        let new = database("R1,10k,0603,Acme,A1,\n", &config);
        let (merged, report) = merge(&base, &new, &config).unwrap();
        let values = &merged.components[0].fields["value"];
        assert_eq!(values.len(), 2);
        assert_eq!(values[1].method, crate::database::Method::Transcribed);
        assert_eq!(report.updated, vec!["Acme A1".to_string()]);
    }

    #[test]
    fn data_of_another_licence_is_not_added_and_a_moved_reference_is_told() {
        let config = Config::default();
        let mut base = database("R1,10k,0603,Acme,A1,\n", &config);
        base.components[0].licence = Some("CC0".into());
        let new = database("R2,12k,0603,Acme,A1,\nR1,1k,0603,Acme,B2,\n", &config);
        let (merged, report) = merge(&base, &new, &config).unwrap();
        assert_eq!(merged.components[0], base.components[0]);
        assert_eq!(report.licence_kept, vec!["Acme A1".to_string()]);
        assert_eq!(report.shared_references, vec!["R1".to_string()]);
    }

    #[test]
    fn a_reference_that_differs_only_in_letter_case_is_not_added_twice_in_any_script() {
        let config = Config::default();
        let base = database("\u{c9}1,10k,0603,Acme,A1,\nr1,10k,0603,Acme,A1,\n", &config);
        let new = database("\u{e9}1,10k,0603,Acme,A1,\nR1,10k,0603,Acme,A1,\n", &config);
        let (merged, report) = merge(&base, &new, &config).unwrap();
        assert_eq!(merged, base);
        assert!(report.updated.is_empty() && report.shared_references.is_empty());
    }

    #[test]
    fn a_merge_that_would_pass_a_limit_is_refused() {
        let config = Config::default();
        let base = database("R1,10k,0603,Acme,A1,\n", &config);
        let new = database("R2,1k,0603,Acme,B2,\n", &config);
        let small = Config {
            max_components: 1,
            ..Config::default()
        };
        assert!(merge(&base, &new, &small).is_err());
    }
}
