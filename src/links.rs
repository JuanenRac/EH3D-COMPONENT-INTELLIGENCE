// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - src/links.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The link between a record and the symbols and footprints of the libraries that exist.
//!
//! The libraries are not read here. The design tool indexes a folder of EAGLE and KiCad libraries (`phoenix libindex`) and writes a
//! `phoenix-libindex/1` file: for each footprint and symbol its file, its name, the hash of its content and how many pads or pins it has.
//! A link of a record names one of those items and keeps the hash it had when the link was made, so that a later index shows when the
//! drawing changed or disappeared. Nothing is chosen for the person: a link is written only when it is asked for, it is never marked verified
//! here, and a verified record is never changed.

use crate::config::Config;
use crate::database::{Component, Database, Link, LinkKind, Status};
use crate::error::CintError;
use crate::words::Msg;
use crate::Code;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The format of the index that the design tool writes.
pub const INDEX_FORMAT: &str = "phoenix-libindex/1";

/// A finding of the design tool about an item of a library.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ItemFinding {
    /// Its code, such as `PHOENIX-LIBIDX-001`.
    pub code: String,
}

/// A footprint or a symbol of the index. Keys this program does not use are not read.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct IndexItem {
    /// The path of the library file, relative to the indexed folder.
    pub file: String,
    /// `footprint` or `symbol`.
    pub kind: String,
    /// The name.
    pub name: String,
    /// The hash of the content.
    pub hash: String,
    /// How many pads or pins it has.
    #[serde(default)]
    pub count: u64,
    /// What the design tool found wrong with its drawing.
    #[serde(default)]
    pub findings: Vec<ItemFinding>,
}

#[derive(Deserialize)]
struct IndexFile {
    format: String,
    items: Vec<IndexItem>,
}

/// The items of an index, by kind, library file and name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryIndex {
    items: BTreeMap<(LinkKind, String, String), Vec<IndexItem>>,
}

impl LibraryIndex {
    /// Read a `phoenix-libindex/1` file, within the bounds of the configuration.
    pub fn from_json(text: &str, config: &Config) -> Result<LibraryIndex, CintError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.len() as u64 > config.max_index_bytes {
            return Err(CintError::TooLarge {
                what: "library index bytes",
            });
        }
        if !text.trim_start().starts_with('{') {
            return Err(CintError::BadIndex("a JSON object was expected".into()));
        }
        let file: IndexFile =
            serde_json::from_str(text).map_err(|e| CintError::BadIndex(e.to_string()))?;
        if file.format != INDEX_FORMAT {
            return Err(CintError::BadIndex(format!(
                "the format is `{}`, not `{INDEX_FORMAT}`",
                file.format
            )));
        }
        let mut index = LibraryIndex::default();
        for item in file.items {
            let kind = match item.kind.as_str() {
                "symbol" => LinkKind::Symbol,
                "footprint" => LinkKind::Footprint,
                _ => continue,
            };
            index
                .items
                .entry((kind, item.file.clone(), item.name.clone()))
                .or_default()
                .push(item);
        }
        Ok(index)
    }

    /// Every item of this kind with this name in this library file.
    pub fn find(&self, kind: LinkKind, library: &str, name: &str) -> &[IndexItem] {
        self.items
            .get(&(kind, library.to_string(), name.to_string()))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

/// Something wrong with a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkFinding {
    /// The code.
    pub code: Code,
    /// The manufacturer of the record.
    pub manufacturer: String,
    /// The part number of the record.
    pub part_number: String,
    /// Symbol or footprint.
    pub kind: LinkKind,
    /// The library file.
    pub library: String,
    /// The name of the item.
    pub name: String,
    /// The sentence that says what is wrong.
    pub message: Msg,
    /// What fills the places of the sentence.
    pub values: Vec<String>,
}

impl LinkFinding {
    /// A finding that the design tool already reported about the drawing is told but does not fail the check.
    pub fn is_warning(&self) -> bool {
        self.code == Code::LibraryFinding
    }
}

fn finding(
    c: &Component,
    link: &Link,
    code: Code,
    message: Msg,
    values: Vec<String>,
) -> LinkFinding {
    LinkFinding {
        code,
        manufacturer: c.manufacturer.clone(),
        part_number: c.part_number.clone(),
        kind: link.kind,
        library: link.library.clone(),
        name: link.name.clone(),
        message,
        values,
    }
}

/// Check every link of the database against an index, in the order of the records and of their links.
///
/// A link is wrong when the item is not in the index, when its content is not the one the link recorded, or when the symbols of the record have
/// more pins together than a footprint of the record has pads. Fewer pins than pads is not a finding: thermal and mechanical pads have no pin.
pub fn check_links(db: &Database, index: &LibraryIndex) -> Vec<LinkFinding> {
    let mut out = Vec::new();
    for c in &db.components {
        let mut pins = 0u64;
        let mut footprints: Vec<(&Link, u64)> = Vec::new();
        for link in &c.links {
            let items = index.find(link.kind, &link.library, &link.name);
            if items.is_empty() {
                out.push(finding(
                    c,
                    link,
                    Code::MissingLink,
                    Msg::Missing,
                    Vec::new(),
                ));
                continue;
            }
            if link.sha256.is_empty() {
                out.push(finding(c, link, Code::ChangedLink, Msg::NoHash, Vec::new()));
                continue;
            }
            let Some(item) = items.iter().find(|i| i.hash == link.sha256) else {
                out.push(finding(
                    c,
                    link,
                    Code::ChangedLink,
                    Msg::Changed,
                    Vec::new(),
                ));
                continue;
            };
            match link.kind {
                LinkKind::Symbol => pins = pins.saturating_add(item.count),
                LinkKind::Footprint => footprints.push((link, item.count)),
            }
            if !item.findings.is_empty() {
                let codes: Vec<&str> = item.findings.iter().map(|f| f.code.as_str()).collect();
                out.push(finding(
                    c,
                    link,
                    Code::LibraryFinding,
                    Msg::DrawingFindings,
                    vec![codes.join(", ")],
                ));
            }
        }
        for (link, pads) in footprints {
            if pins > pads {
                out.push(finding(
                    c,
                    link,
                    Code::PinsExceedPads,
                    Msg::PinsExceedPads,
                    vec![pins.to_string(), pads.to_string()],
                ));
            }
        }
    }
    out
}

/// What asking for a link did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linked {
    /// A new link was added.
    Added,
    /// The link existed with another hash: it has the current one now and is not verified.
    Updated,
    /// The link was already there with this hash; nothing changes.
    Unchanged,
}

/// Why a link was not made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No record has this manufacturer and part number.
    NoRecord,
    /// The record is verified: a person changes it by hand.
    Verified,
    /// The index has no such item.
    NotInIndex,
    /// The library file holds several items of this name with different content, so none can be named.
    Ambiguous,
    /// The record already holds as many links as the settings allow.
    Full,
    /// Several records have this manufacturer and part number, so none can be chosen.
    Duplicate,
}

impl Refusal {
    /// The sentence that says it.
    pub fn message(self) -> Msg {
        match self {
            Refusal::NoRecord => Msg::NoRecord,
            Refusal::Verified => Msg::RecordVerified,
            Refusal::NotInIndex => Msg::Missing,
            Refusal::Ambiguous => Msg::Ambiguous,
            Refusal::Full => Msg::Full,
            Refusal::Duplicate => Msg::DuplicateRecord,
        }
    }
}

/// Which item a link is asked to name.
#[derive(Debug, Clone, Copy)]
pub struct Target<'a> {
    /// Symbol or footprint.
    pub kind: LinkKind,
    /// The library file, as the index writes it.
    pub library: &'a str,
    /// The name of the item.
    pub name: &'a str,
}

/// Link the record of `manufacturer` and `part_number` to an item of the index. The database changes only when the answer is `Added` or `Updated`.
pub fn add_link(
    db: &mut Database,
    manufacturer: &str,
    part_number: &str,
    target: Target<'_>,
    index: &LibraryIndex,
    config: &Config,
) -> Result<Linked, Refusal> {
    let wanted = (
        manufacturer.trim().to_lowercase(),
        part_number.trim().to_lowercase(),
    );
    let mut matches = db.components.iter_mut().filter(|c| c.identity() == wanted);
    let c = matches.next().ok_or(Refusal::NoRecord)?;
    if matches.next().is_some() {
        return Err(Refusal::Duplicate);
    }
    let items = index.find(target.kind, target.library, target.name);
    let first = items.first().ok_or(Refusal::NotInIndex)?;
    if items.iter().any(|i| i.hash != first.hash) {
        return Err(Refusal::Ambiguous);
    }
    let existing = c.links.iter().position(|l| {
        l.kind == target.kind && l.library == target.library && l.name == target.name
    });
    if let Some(at) = existing {
        if c.links[at].sha256 == first.hash {
            return Ok(Linked::Unchanged);
        }
    }
    if c.status == Status::Verified {
        return Err(Refusal::Verified);
    }
    match existing {
        Some(at) => {
            c.links[at].sha256 = first.hash.clone();
            c.links[at].verified = false;
            Ok(Linked::Updated)
        }
        None => {
            if c.links.len() >= config.max_links {
                return Err(Refusal::Full);
            }
            c.links.push(Link {
                kind: target.kind,
                library: target.library.to_string(),
                name: target.name.to_string(),
                sha256: first.hash.clone(),
                verified: false,
            });
            Ok(Linked::Added)
        }
    }
}
