// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - tests/footprints.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The links between records and the symbols and footprints of the libraries, against the index that `phoenix libindex` writes.
//! `examples/libindex-small.json` is the output of that command over two KiCad files written by hand (a resistor symbol and a 0603 footprint).

use eh3d_component_intelligence::cli::run;
use eh3d_component_intelligence::config::Config;
use eh3d_component_intelligence::database::{Database, Link, LinkKind, Status};
use eh3d_component_intelligence::links::{
    add_link, check_links, LibraryIndex, Linked, Refusal, Target,
};
use eh3d_component_intelligence::Code;

const INDEX: &str = include_str!("../examples/libindex-small.json");

const DATABASE: &str = r#"{"components":[{"manufacturer":"Acme","part_number":"R10K","origin":{"kind":"manual"},
    "licence":"own notes","fields":{"value":[{"value":"10k","method":"transcribed","source":"data sheet"}]}}]}"#;

const SYMBOL: Target<'static> = Target {
    kind: LinkKind::Symbol,
    library: "Device.kicad_sym",
    name: "R",
};
const FOOTPRINT: Target<'static> = Target {
    kind: LinkKind::Footprint,
    library: "R0603.kicad_mod",
    name: "R0603",
};

fn index() -> LibraryIndex {
    LibraryIndex::from_json(INDEX, &Config::default()).unwrap()
}

fn database() -> Database {
    Database::from_json(DATABASE, &Config::default()).unwrap()
}

fn linked() -> Database {
    let mut db = database();
    for target in [SYMBOL, FOOTPRINT] {
        let done = add_link(
            &mut db,
            "acme",
            "r10k",
            target,
            &index(),
            &Config::default(),
        );
        assert_eq!(done, Ok(Linked::Added));
    }
    db
}

fn codes(db: &Database, index: &LibraryIndex) -> Vec<Code> {
    check_links(db, index).iter().map(|f| f.code).collect()
}

#[test]
fn a_record_points_to_a_symbol_and_a_footprint_of_the_design_tool() {
    let db = linked();
    let links = &db.components[0].links;
    assert_eq!(links.len(), 2);
    assert!(links.iter().all(|l| !l.verified && l.sha256.len() == 64));
    assert!(codes(&db, &index()).is_empty());
    assert!(db.check(&Config::default()).is_empty());
    // the file keeps them and reads them back
    let text = db.to_canonical_json().unwrap();
    assert_eq!(
        Database::from_json(&text, &Config::default())
            .unwrap()
            .components[0]
            .links
            .len(),
        2
    );
    // a record without links is written as before
    assert!(!database().to_canonical_json().unwrap().contains("links"));
}

#[test]
fn an_item_that_is_gone_or_changed_is_found() {
    let db = linked();
    let empty = LibraryIndex::from_json(
        r#"{"format":"phoenix-libindex/1","items":[]}"#,
        &Config::default(),
    )
    .unwrap();
    assert_eq!(codes(&db, &empty), vec![Code::MissingLink; 2]);

    let hash = db.components[0].links[1].sha256.clone();
    let changed = INDEX.replace(&hash, &"0".repeat(64));
    let changed = LibraryIndex::from_json(&changed, &Config::default()).unwrap();
    assert_eq!(codes(&db, &changed), vec![Code::ChangedLink]);

    let mut no_hash = db.clone();
    no_hash.components[0].links[0].sha256.clear();
    assert_eq!(codes(&no_hash, &index()), vec![Code::ChangedLink]);
}

#[test]
fn more_pins_than_pads_is_found_and_more_pads_than_pins_is_not() {
    let db = linked();
    let count = |symbol: u64, footprint: u64| {
        let text = INDEX
            .replace('\r', "")
            .replacen("\"count\": 2", &format!("\"count\": {symbol}"), 1)
            .replacen(
                "\"count\": 2,\n      \"file\": \"R0603",
                &format!("\"count\": {footprint},\n      \"file\": \"R0603"),
                1,
            );
        LibraryIndex::from_json(&text, &Config::default()).unwrap()
    };
    assert_eq!(codes(&db, &count(3, 2)), vec![Code::PinsExceedPads]);
    assert!(codes(&db, &count(2, 2)).is_empty());
}

#[test]
fn findings_of_the_drawing_are_warnings() {
    let db = linked();
    let text = INDEX.replacen(
        "\"findings\": []",
        "\"findings\": [{\"code\": \"PHOENIX-LIBIDX-010\", \"detail\": \"x\"}]",
        1,
    );
    let found = check_links(
        &db,
        &LibraryIndex::from_json(&text, &Config::default()).unwrap(),
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code, Code::LibraryFinding);
    assert!(found[0].is_warning());
}

#[test]
fn a_link_is_refused_without_changing_anything() {
    let config = Config::default();
    let mut db = database();
    let gone = Target {
        name: "R0402",
        ..FOOTPRINT
    };
    assert_eq!(
        add_link(&mut db, "Acme", "R10K", gone, &index(), &config),
        Err(Refusal::NotInIndex)
    );
    assert_eq!(
        add_link(&mut db, "Acme", "none", SYMBOL, &index(), &config),
        Err(Refusal::NoRecord)
    );
    let none = Config {
        max_links: 0,
        ..Config::default()
    };
    assert_eq!(
        add_link(&mut db, "Acme", "R10K", SYMBOL, &index(), &none),
        Err(Refusal::Full)
    );
    db.components[0].status = Status::Verified;
    assert_eq!(
        add_link(&mut db, "Acme", "R10K", SYMBOL, &index(), &config),
        Err(Refusal::Verified)
    );
    assert!(db.components[0].links.is_empty());
}

#[test]
fn a_part_with_two_records_takes_no_link() {
    let mut db = database();
    let second = db.components[0].clone();
    db.components.push(second);
    assert_eq!(
        add_link(
            &mut db,
            "Acme",
            "R10K",
            SYMBOL,
            &index(),
            &Config::default()
        ),
        Err(Refusal::Duplicate)
    );
    assert!(db.components.iter().all(|c| c.links.is_empty()));
}

#[test]
fn linking_again_updates_the_hash_and_takes_the_verification_away() {
    let config = Config::default();
    let mut db = linked();
    db.components[0].links[0].verified = true;
    assert_eq!(
        add_link(&mut db, "Acme", "R10K", SYMBOL, &index(), &config),
        Ok(Linked::Unchanged)
    );
    assert!(db.components[0].links[0].verified);
    db.components[0].links[0].sha256 = "old".into();
    assert_eq!(
        add_link(&mut db, "Acme", "R10K", SYMBOL, &index(), &config),
        Ok(Linked::Updated)
    );
    assert!(!db.components[0].links[0].verified);
    assert_eq!(db.components[0].links.len(), 2);
}

#[test]
fn a_verified_record_needs_verified_links_and_a_link_needs_its_names() {
    let config = Config::default();
    let mut db = linked();
    db.components[0].status = Status::Verified;
    let found: Vec<Code> = db.check(&config).iter().map(|f| f.code).collect();
    assert_eq!(found, vec![Code::VerifiedWithPending]);
    for link in &mut db.components[0].links {
        link.verified = true;
    }
    assert!(db.check(&config).is_empty());
    db.components[0].links.push(Link {
        kind: LinkKind::Symbol,
        library: " ".into(),
        name: "R".into(),
        sha256: String::new(),
        verified: true,
    });
    let twice = db.components[0].links[0].clone();
    db.components[0].links.push(twice);
    let found: Vec<Code> = db.check(&config).iter().map(|f| f.code).collect();
    assert_eq!(
        found,
        vec![Code::VerifiedWithPending, Code::BadRecord, Code::BadRecord]
    );
}

#[test]
fn an_index_of_another_format_or_too_large_is_refused() {
    let config = Config::default();
    for text in [
        "[]",
        "{",
        r#"{"items":[]}"#,
        r#"{"format":"phoenix-libindex/2","items":[]}"#,
    ] {
        assert!(LibraryIndex::from_json(text, &config).is_err(), "{text}");
    }
    let small = Config {
        max_index_bytes: 10,
        ..Config::default()
    };
    assert!(LibraryIndex::from_json(INDEX, &small).is_err());
}

#[test]
fn the_commands_link_and_check_links_answer_in_the_language_asked() {
    let work = tempfile::tempdir().unwrap();
    let db = work.path().join("db.json");
    let index = work.path().join("index.json");
    std::fs::write(&db, DATABASE).unwrap();
    std::fs::write(&index, INDEX).unwrap();
    let (db, index) = (db.to_str().unwrap(), index.to_str().unwrap());
    let call = |list: &[&str]| {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap())
    };
    let link = [
        "link",
        db,
        "Acme",
        "R10K",
        "footprint",
        "R0603.kicad_mod",
        "R0603",
        index,
    ];
    let (code, out) = call(&[&link[..], &["--lang", "pt"]].concat());
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("ligação adicionada"), "{out}");
    let (code, out) = call(&[&link[..], &["--lang", "es"]].concat());
    assert_eq!(code, 0);
    assert!(out.contains("ya estaba"), "{out}");
    let (code, out) = call(&["check-links", db, index, "--lang", "en"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("1 links checked, 0 problems, 0 warnings"),
        "{out}"
    );

    let mut gone = link;
    gone[6] = "R0402";
    assert_eq!(call(&[&gone[..], &["--lang", "en"]].concat()).0, 1);
    let mut wrong = link;
    wrong[4] = "model";
    assert_eq!(call(&wrong).0, 2);
    assert_eq!(call(&["check-links", db, index, "--lang", "xx"]).0, 2);

    let empty = work.path().join("empty.json");
    std::fs::write(&empty, r#"{"format":"phoenix-libindex/1","items":[]}"#).unwrap();
    let (code, out) = call(&["check-links", db, empty.to_str().unwrap(), "--lang", "de"]);
    assert_eq!(code, 1);
    assert!(out.contains("PHOENIX-CINT-008"), "{out}");
}
