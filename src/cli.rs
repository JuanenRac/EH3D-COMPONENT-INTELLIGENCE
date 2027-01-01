// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the checks live in the other modules.
//!
//! Exit codes: 0 everything is as expected, 1 the database has findings (or an export was refused), 2 the input or the arguments are unusable.

use crate::config::Config;
use crate::database::{Database, Finding, LinkKind, Status};
use crate::error::CintError;
use crate::import::{import_csv, Imported};
use crate::issue::{ImportCode, Issue};
use crate::links::{add_link, check_links, LibraryIndex, Linked, Target};
use crate::merge::merge;
use crate::store::{lock_for_edit, write_atomic, EditLock};
use crate::words::{say, Msg};
use eh3d_cli_kit::out::CheckedOut;
use eh3d_cli_kit::text::one_line;
use eh3d_i18n::Lang;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

const USAGE: &str = "\
eh3d-component-intelligence [--config FILE] <command>

  check <database.json>                    list what is wrong: missing sources, conflicts, pending fields, missing licences
  show <database.json> <manufacturer> <part>
                                           print one component with the observations of every field
  export <database.json> [<file>]          print the database for redistribution, or write it to a new file; refused while a record has no
                                           licence or is marked verified while something contradicts it. References, links and names of imported files
                                           are left out unless the settings say export_keeps_design = yes
  list <database.json>                     one line per component: manufacturer, part number, status, references
  check-csv <parts.csv>                    read a CSV list of parts and report every problem; writes nothing
  import <parts.csv> <database.json> [--overwrite | --merge]
                                           make a database file from a CSV list of parts; an existing file is
                                           replaced only with --overwrite. With --merge the file must exist and the import only adds to it: new parts,
                                           and new values and references on draft records; a verified record is never changed
  link <database.json> <manufacturer> <part> symbol|footprint <library> <name> <index.json>
                                           point a record to a symbol or a footprint of the index that `phoenix libindex` writes; never verified,
                                           and a verified record is never changed
  check-links <database.json> <index.json> say which links are gone, changed or have more pins than pads

`link` and `check-links` speak the language of the system, or the one of `--lang en|es|de|fr|it|ja|zh|pt`.

Exit codes: 0 nothing found, 1 findings or a refused export, 2 unusable input (a CSV problem prints its EH3D-CINT code and line).
";

/// The bytes of a regular file of at most `limit` bytes. A device or a pipe reports no bytes and has no end, so the size limit would not hold for it:
/// only a regular file is read, and a file that grows while it is read is stopped at the limit.
fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, CintError> {
    let io = |source| CintError::Io {
        path: path.to_path_buf(),
        source,
    };
    let meta = fs::metadata(path).map_err(io)?;
    if !meta.is_file() {
        return Err(io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "it is not a regular file",
        )));
    }
    if meta.len() > limit {
        return Err(CintError::TooLarge { what: "input file" });
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(io)?;
    if bytes.len() as u64 > limit {
        return Err(CintError::TooLarge { what: "input file" });
    }
    Ok(bytes)
}

fn read_text(path: &Path, limit: u64) -> Result<String, CintError> {
    let bytes = read_bounded(path, limit)?;
    String::from_utf8(bytes).map_err(|_| CintError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ),
    })
}

fn print_findings(findings: &[Finding], out: &mut dyn Write) {
    for f in findings {
        let line = format!(
            "{} {} {}{}: {}",
            f.code.as_str(),
            f.manufacturer,
            f.part_number,
            f.field
                .as_ref()
                .map(|n| format!(" [{n}]"))
                .unwrap_or_default(),
            f.message
        );
        let _ = writeln!(out, "{}", one_line(&line));
    }
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut::new(out);
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = out.write_all(USAGE.as_bytes());
        return 0;
    }
    match dispatch(args, out, err) {
        Ok(code) => code,
        Err(None) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Some(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            2
        }
    }
}

/// `most` is where the reader stops looking: a list that long is not a total.
fn print_issues(issues: &[Issue], most: usize, err: &mut dyn Write) {
    for issue in issues {
        let _ = writeln!(err, "{}", one_line(&issue.to_string()));
    }
    let count = issues.len();
    let _ = if count >= most {
        writeln!(
            err,
            "# the first {count} problems, there may be more, nothing was imported"
        )
    } else {
        writeln!(err, "# {count} problems, nothing was imported")
    };
}

/// Read a CSV file and turn it into a database. A problem of the file is printed on `err` and gives `Ok(None)`; an unreadable file is an error.
fn read_csv(
    path: &str,
    config: &Config,
    err: &mut dyn Write,
) -> Result<Option<Imported>, CintError> {
    let path = Path::new(path);
    let bytes = match read_bounded(path, config.csv_max_bytes as u64) {
        Ok(bytes) => bytes,
        Err(CintError::TooLarge { .. }) => {
            let issue = Issue::new(
                ImportCode::TooLarge,
                0,
                format!("the file is larger than {} bytes", config.csv_max_bytes),
            );
            print_issues(&[issue], usize::MAX, err);
            return Ok(None);
        }
        Err(other) => return Err(other),
    };
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match import_csv(&bytes, &name, config) {
        Ok(imported) => Ok(Some(imported)),
        Err(issues) => {
            print_issues(&issues, config.csv_max_issues, err);
            Ok(None)
        }
    }
}

/// The right to change a database that is there, held while it is read and written; a refusal is printed and gives the exit code.
fn hold(path: &str, err: &mut dyn Write) -> Result<Option<EditLock>, i32> {
    let path = Path::new(path);
    if !path.exists() {
        return Ok(None);
    }
    lock_for_edit(path).map(Some).map_err(|issue| {
        let _ = writeln!(err, "{issue}");
        2
    })
}

fn dispatch(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, Option<CintError>> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(None);
        }
        config = Config::parse(&read_text(Path::new(&args[1]), 1024 * 1024).map_err(Some)?)
            .map_err(Some)?;
        args.drain(..2);
    }
    // the language of the sentences of the commands about links
    let mut lang = None;
    if let Some(at) = args.iter().position(|a| a == "--lang") {
        let chosen = args
            .get(at + 1)
            .and_then(|code| Lang::ALL.into_iter().find(|l| l.code() == code));
        let (Some(chosen), true) = (chosen, matches!(args[0].as_str(), "link" | "check-links"))
        else {
            return Err(None);
        };
        lang = Some(chosen);
        args.drain(at..at + 2);
    }
    let lang = lang.unwrap_or_else(Lang::from_env);
    let load = |path: &String| -> Result<Database, Option<CintError>> {
        let text = read_text(Path::new(path), config.max_database_bytes).map_err(Some)?;
        Database::from_json(&text, &config).map_err(Some)
    };
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    match rest.as_slice() {
        ["check", _] => {
            let db = load(&args[1])?;
            let findings = db.check(&config);
            print_findings(&findings, out);
            let _ = writeln!(
                out,
                "# {} components, {} findings",
                db.components.len(),
                findings.len()
            );
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        ["show", _, manufacturer, part] => {
            let db = load(&args[1])?;
            match db.find(manufacturer, part) {
                Some(c) => {
                    let same = db
                        .components
                        .iter()
                        .filter(|o| o.identity() == c.identity())
                        .count();
                    if same > 1 {
                        let _ = writeln!(
                            err,
                            "{}",
                            say(Msg::ShowFirst, lang, &[same.to_string().as_str()])
                        );
                    }
                    let text = serde_json::to_string_pretty(c)
                        .map_err(|e| Some(CintError::BadJson(e.to_string())))?;
                    let _ = writeln!(out, "{text}");
                    Ok(0)
                }
                None => {
                    let _ = writeln!(
                        err,
                        "{}",
                        one_line(&format!(
                            "no component {manufacturer} {part} in the database"
                        ))
                    );
                    Ok(1)
                }
            }
        }
        ["export", _] | ["export", _, _] => {
            let db = load(&args[1])?;
            match db.export(&config) {
                Ok(text) => {
                    // what `check` would have said goes along, away from the data
                    print_findings(&db.check(&config), err);
                    match args.get(2) {
                        // a file keeps its characters as they are, which a redirection of a shell may not
                        Some(file) => {
                            if let Err(issue) = write_atomic(Path::new(file), &text, false) {
                                let _ = writeln!(err, "{issue}");
                                return Ok(2);
                            }
                        }
                        None => {
                            let _ = writeln!(out, "{text}");
                        }
                    }
                    Ok(0)
                }
                Err(findings) => {
                    print_findings(&findings, out);
                    Ok(1)
                }
            }
        }
        ["list", _] => {
            let db = load(&args[1])?;
            for c in &db.components {
                let line = format!(
                    "{} {} [{}] references: {}",
                    c.manufacturer,
                    c.part_number,
                    match c.status {
                        Status::Draft => "draft",
                        Status::Verified => "verified",
                    },
                    if c.references.is_empty() {
                        "-".to_string()
                    } else {
                        c.references.join(" ")
                    }
                );
                let _ = writeln!(out, "{}", one_line(&line));
            }
            let _ = writeln!(out, "# {} components", db.components.len());
            Ok(0)
        }
        ["check-csv", _] => match read_csv(&args[1], &config, err).map_err(Some)? {
            // the same answer as `import`, which writes nothing from such a file
            Some(imported) if imported.rows == 0 => {
                let _ = writeln!(err, "# the CSV has no data rows");
                Ok(2)
            }
            Some(imported) => {
                let _ = writeln!(
                    out,
                    "# {} rows, {} components, no problems",
                    imported.rows,
                    imported.database.components.len()
                );
                Ok(0)
            }
            None => Ok(2),
        },
        ["import", _, _, "--merge"] => {
            let _held = match hold(&args[2], err) {
                Ok(held) => held,
                Err(code) => return Ok(code),
            };
            let existing = load(&args[2])?;
            let Some(imported) = read_csv(&args[1], &config, err).map_err(Some)? else {
                return Ok(2);
            };
            if imported.rows == 0 {
                let _ = writeln!(err, "# the CSV has no data rows, nothing was written");
                return Ok(2);
            }
            let (database, report) = merge(&existing, &imported.database, &config).map_err(Some)?;
            let text = database.to_canonical_json().map_err(Some)?;
            // what is written must be readable again under the same limits
            Database::from_json(&text, &config).map_err(Some)?;
            if database != existing {
                if let Err(issue) = write_atomic(Path::new(&args[2]), &text, true) {
                    let _ = writeln!(err, "{issue}");
                    return Ok(2);
                }
            }
            for (what, parts) in [
                ("added", &report.added),
                ("updated", &report.updated),
                ("kept as verified", &report.verified_kept),
                ("kept because of its licence", &report.licence_kept),
                ("reference on more than one part", &report.shared_references),
            ] {
                for part in parts {
                    let _ = writeln!(out, "{}", one_line(&format!("{what}: {part}")));
                }
            }
            let _ = writeln!(
                out,
                "# {} added, {} updated, {} left as they were, {} components in {}",
                report.added.len(),
                report.updated.len(),
                report.verified_kept.len() + report.licence_kept.len(),
                database.components.len(),
                args[2]
            );
            Ok(0)
        }
        ["import", _, _] | ["import", _, _, "--overwrite"] => {
            let overwrite = args.len() == 4;
            let Some(imported) = read_csv(&args[1], &config, err).map_err(Some)? else {
                return Ok(2);
            };
            if imported.rows == 0 {
                let _ = writeln!(err, "# the CSV has no data rows, nothing was written");
                return Ok(2);
            }
            let text = imported.database.to_canonical_json().map_err(Some)?;
            // what is written must be readable again under the same limits, before it replaces anything
            Database::from_json(&text, &config).map_err(Some)?;
            if let Err(issue) = write_atomic(Path::new(&args[2]), &text, overwrite) {
                let _ = writeln!(err, "{issue}");
                return Ok(2);
            }
            let _ = writeln!(
                out,
                "# {} rows, {} components written to {}",
                imported.rows,
                imported.database.components.len(),
                args[2]
            );
            Ok(0)
        }
        ["link", _, manufacturer, part, kind, library, name, index] => {
            let kind = match *kind {
                "symbol" => LinkKind::Symbol,
                "footprint" => LinkKind::Footprint,
                _ => return Err(None),
            };
            let _held = match hold(&args[1], err) {
                Ok(held) => held,
                Err(code) => return Ok(code),
            };
            let mut db = load(&args[1])?;
            let index = load_index(index, &config).map_err(Some)?;
            let target = Target {
                kind,
                library,
                name,
            };
            let subject = format!("{manufacturer} {part} [{} {library}::{name}]", kind.word());
            let done = match add_link(&mut db, manufacturer, part, target, &index, &config) {
                Ok(done) => done,
                Err(refusal) => {
                    let line = format!("{subject}: {}", say(refusal.message(), lang, &[]));
                    let _ = writeln!(out, "{}", one_line(&line));
                    return Ok(1);
                }
            };
            let message = match done {
                Linked::Added => Msg::Added,
                Linked::Updated => Msg::Updated,
                Linked::Unchanged => Msg::Unchanged,
            };
            if done != Linked::Unchanged {
                let text = db.to_canonical_json().map_err(Some)?;
                // what is written must be readable again under the same limits
                Database::from_json(&text, &config).map_err(Some)?;
                if let Err(issue) = write_atomic(Path::new(&args[1]), &text, true) {
                    let _ = writeln!(err, "{issue}");
                    return Ok(2);
                }
            }
            let line = format!("{subject}: {}", say(message, lang, &[]));
            let _ = writeln!(out, "{}", one_line(&line));
            Ok(0)
        }
        ["check-links", _, index] => {
            let db = load(&args[1])?;
            let index = load_index(index, &config).map_err(Some)?;
            let findings = check_links(&db, &index);
            for f in &findings {
                let values: Vec<&str> = f.values.iter().map(String::as_str).collect();
                let line = format!(
                    "{} {} {} [{} {}::{}]: {}",
                    f.code.as_str(),
                    f.manufacturer,
                    f.part_number,
                    f.kind.word(),
                    f.library,
                    f.name,
                    say(f.message, lang, &values)
                );
                let _ = writeln!(out, "{}", one_line(&line));
            }
            let links: usize = db.components.iter().map(|c| c.links.len()).sum();
            let warnings = findings.iter().filter(|f| f.is_warning()).count();
            let problems = findings.len() - warnings;
            let summary = say(
                Msg::Summary,
                lang,
                &[
                    &links.to_string(),
                    &problems.to_string(),
                    &warnings.to_string(),
                ],
            );
            let _ = writeln!(out, "# {summary}");
            Ok(if problems == 0 { 0 } else { 1 })
        }
        _ => Err(None),
    }
}

/// Read an index of libraries within the limit of the settings.
fn load_index(path: &str, config: &Config) -> Result<LibraryIndex, CintError> {
    let text = read_text(Path::new(path), config.max_index_bytes)?;
    LibraryIndex::from_json(&text, config)
}

#[cfg(test)]
mod tests {
    #[test]
    fn merge_adds_to_a_database_and_leaves_a_verified_record_alone() {
        let folder = std::env::temp_dir().join(format!("eh3d-cint-merge-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (base, new, db) = (
            folder.join("base.csv"),
            folder.join("new.csv"),
            folder.join("db.json"),
        );
        let head = "reference,value,package,manufacturer,mpn,datasheet\n";
        std::fs::write(&base, format!("{head}R1,10k,0603,Acme,A1,\n")).unwrap();
        std::fs::write(
            &new,
            format!("{head}R2,12k,0603,Acme,A1,\nC1,1u,0402,Other,C3,\n"),
        )
        .unwrap();
        let (base, new, db) = (
            base.to_str().unwrap(),
            new.to_str().unwrap(),
            db.to_str().unwrap(),
        );
        // there is nothing to merge into yet
        assert_eq!(call(&["import", new, db, "--merge"]).0, 2);
        assert_eq!(call(&["import", base, db]).0, 0);
        let verified = std::fs::read_to_string(db)
            .unwrap()
            .replace("\"draft\"", "\"verified\"");
        std::fs::write(db, &verified).unwrap();
        let (code, out, err) = call(&["import", new, db, "--merge"]);
        assert_eq!(code, 0, "{err}");
        assert!(out.contains("kept as verified: Acme A1"), "{out}");
        assert!(out.contains("added: Other C3"), "{out}");
        let merged = std::fs::read_to_string(db).unwrap();
        assert!(
            !merged.contains("12k") && merged.contains("Other"),
            "{merged}"
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    use super::*;

    fn call(list: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    const GOOD: &str = r#"{"components":[{"manufacturer":"Acme","part_number":"X1","origin":{"kind":"manual"},
        "licence":"own notes","fields":{"vcc_max":[{"value":"3.6 V","method":"transcribed","source":"data sheet"}]}}]}"#;
    const BAD: &str = r#"{"components":[{"manufacturer":"Acme","part_number":"X2","origin":{"kind":"manual"},
        "fields":{"vcc_max":[{"value":"3.6 V","method":"transcribed","source":"a"},{"value":"5 V","method":"transcribed","source":"b"}]}}]}"#;

    #[test]
    fn check_show_and_export_exit_codes() {
        let work = tempfile::tempdir().unwrap();
        let good = work.path().join("good.json");
        let bad = work.path().join("bad.json");
        fs::write(&good, GOOD).unwrap();
        fs::write(&bad, BAD).unwrap();
        let (good, bad) = (good.to_str().unwrap(), bad.to_str().unwrap());
        let (code, text, _) = call(&["check", good]);
        assert_eq!(code, 0);
        assert!(text.contains("1 components, 0 findings"));
        let (code, text, _) = call(&["check", bad]);
        assert_eq!(code, 1);
        assert!(text.contains("PHOENIX-CINT-003") && text.contains("PHOENIX-CINT-006"));
        assert_eq!(call(&["show", good, "acme", "x1"]).0, 0);
        assert_eq!(call(&["show", good, "acme", "nope"]).0, 1);
        assert_eq!(call(&["export", good]).0, 0);
        let (code, text, _) = call(&["export", bad]);
        assert_eq!(code, 1);
        assert!(text.contains("PHOENIX-CINT-006") && !text.contains("\"components\""));
    }

    #[test]
    fn bad_input_and_bad_arguments_exit_2() {
        let work = tempfile::tempdir().unwrap();
        let broken = work.path().join("broken.json");
        fs::write(&broken, "{").unwrap();
        let (code, _, err) = call(&["check", broken.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("cannot be read"));
        assert_eq!(call(&[]).0, 2);
        assert_eq!(call(&["check"]).0, 2);
        assert_eq!(call(&["nothing", "x"]).0, 2);
        assert_eq!(call(&["check", "no-such-file.json"]).0, 2);
        assert_eq!(call(&["--config", "x"]).0, 2);
    }

    #[test]
    fn export_writes_a_new_file_that_can_be_read_again() {
        let work = tempfile::tempdir().unwrap();
        let (good, copy) = (work.path().join("good.json"), work.path().join("copy.json"));
        fs::write(&good, GOOD.replace("3.6 V", "10 k\u{3a9}")).unwrap();
        let (good, copy) = (good.to_str().unwrap(), copy.to_str().unwrap());
        assert_eq!(call(&["export", good, copy]).0, 0);
        assert!(fs::read_to_string(copy).unwrap().contains("10 k\u{3a9}"));
        assert_eq!(call(&["check", copy]).0, 0);
        // an existing file is not replaced
        assert_eq!(call(&["export", good, copy]).0, 2);
    }

    #[test]
    fn a_cut_list_of_problems_says_there_may_be_more() {
        let work = tempfile::tempdir().unwrap();
        let (csv, cfg) = (work.path().join("p.csv"), work.path().join("c.cfg"));
        fs::write(
            &csv,
            "reference,value,package,manufacturer,mpn,datasheet\n,1,a,M,P,\n,1,a,M,P,\n,1,a,M,P,\n",
        )
        .unwrap();
        fs::write(&cfg, "csv_max_issues = 2\n").unwrap();
        let (csv, cfg) = (csv.to_str().unwrap(), cfg.to_str().unwrap());
        let (code, _, err) = call(&["--config", cfg, "check-csv", csv]);
        assert_eq!(code, 2);
        assert!(
            err.contains("the first 2 problems, there may be more"),
            "{err}"
        );
        let (_, _, err) = call(&["check-csv", csv]);
        assert!(err.contains("# 3 problems"), "{err}");
    }

    #[test]
    fn a_settings_file_changes_the_export_rule() {
        let work = tempfile::tempdir().unwrap();
        let bad = work.path().join("bad.json");
        let cfg = work.path().join("c.cfg");
        fs::write(&bad, BAD).unwrap();
        fs::write(&cfg, "require_licence_for_export = off\n").unwrap();
        let (code, text, _) = call(&[
            "--config",
            cfg.to_str().unwrap(),
            "export",
            bad.to_str().unwrap(),
        ]);
        assert_eq!(code, 0);
        assert!(text.contains("\"components\""));
    }

    #[test]
    fn files_saved_with_a_byte_order_mark_are_read_and_a_device_name_is_not_written() {
        let work = tempfile::tempdir().unwrap();
        let (db, cfg) = (work.path().join("db.json"), work.path().join("c.cfg"));
        fs::write(&db, format!("\u{feff}{BAD}")).unwrap();
        fs::write(&cfg, "\u{feff}require_licence_for_export = off\n").unwrap();
        let (db, cfg) = (db.to_str().unwrap(), cfg.to_str().unwrap());
        assert_eq!(call(&["check", db]).0, 1);
        assert_eq!(call(&["--config", cfg, "export", db]).0, 0);
        let csv = work.path().join("p.csv");
        fs::write(
            &csv,
            "reference,value,package,manufacturer,mpn,datasheet\nR1,1k,0603,Acme,A1,\n",
        )
        .unwrap();
        let device = work.path().join("nul.json");
        let (code, _, err) = call(&["import", csv.to_str().unwrap(), device.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("reserved"), "{err}");
        assert!(!device.exists());
    }

    #[test]
    fn only_a_regular_file_is_read_so_the_limit_cannot_be_walked_around() {
        let work = tempfile::tempdir().unwrap();
        let folder = work.path().to_str().unwrap().to_string();
        let commands: [&[&str]; 3] = [
            &["check", &folder],
            &["check-csv", &folder],
            &["import", &folder, "x.json"],
        ];
        for command in commands {
            let (code, _, err) = call(command);
            assert_eq!(code, 2, "{command:?}");
            assert!(err.contains("not a regular file"), "{err}");
        }
        // a device reports no bytes and never ends: it is refused before it is opened
        #[cfg(unix)]
        {
            for command in [["check", "/dev/zero"], ["check-csv", "/dev/zero"]] {
                let (code, _, err) = call(&command);
                assert_eq!(code, 2, "{command:?}");
                assert!(err.contains("not a regular file"), "{err}");
            }
        }
        // a CSV over the limit is still an issue with its code, not an error of the reading
        let csv = work.path().join("big.csv");
        fs::write(&csv, "reference,value\n1,2\n").unwrap();
        let cfg = work.path().join("small.cfg");
        fs::write(&cfg, "csv_max_bytes = 4\n").unwrap();
        let (code, _, err) = call(&[
            "--config",
            cfg.to_str().unwrap(),
            "check-csv",
            csv.to_str().unwrap(),
        ]);
        assert_eq!(code, 2);
        assert!(err.contains("larger than 4 bytes"), "{err}");
    }

    fn example(name: &str) -> String {
        format!("{}/examples/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn the_examples_are_read_whatever_their_encoding_and_line_endings() {
        let (code, text, _) = call(&["check-csv", &example("parts-small.csv")]);
        assert_eq!(code, 0);
        assert!(text.contains("# 4 rows, 3 components, no problems"));
        let (code, text, _) = call(&["check-csv", &example("parts-quotes-crlf.csv")]);
        assert_eq!(code, 0);
        assert!(text.contains("# 3 rows, 3 components, no problems"));
        let (code, text, _) = call(&[
            "--config",
            &example("semicolon.cfg"),
            "check-csv",
            &example("parts-semicolon.csv"),
        ]);
        assert_eq!(code, 0);
        assert!(text.contains("# 2 rows, 2 components, no problems"));
        let (code, _, err) = call(&["check-csv", &example("parts-semicolon.csv")]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-109"));
        let (code, text, _) = call(&[
            "--config",
            &example("settings.cfg"),
            "check-csv",
            &example("parts-small.csv"),
        ]);
        assert_eq!(code, 0);
        assert!(text.contains("4 rows"));
    }

    #[test]
    fn import_writes_the_database_and_check_and_list_read_it_back() {
        let work = tempfile::tempdir().unwrap();
        let out_file = work.path().join("parts.json");
        let out_path = out_file.to_str().unwrap();
        let (code, text, _) = call(&[
            "--config",
            &example("semicolon.cfg"),
            "import",
            &example("parts-semicolon.csv"),
            out_path,
        ]);
        assert_eq!(code, 0);
        assert!(text.contains("# 2 rows, 2 components written to"));
        let written = fs::read_to_string(&out_file).unwrap();
        assert!(written.ends_with("}\n"));
        assert!(written.contains("\"source\": \"parts-semicolon.csv\""));
        assert!(written.contains("\"licence\": \"own notes\""));
        let (code, text, _) = call(&["check", out_path]);
        assert_eq!(code, 0, "{text}");
        let (code, text, _) = call(&["list", out_path]);
        assert_eq!(code, 0);
        assert_eq!(
            text,
            "Yageo RC0402FR-071K5L [draft] references: R2\n\
Yageo RC0402FR-074K7L [draft] references: R1\n\
# 2 components\n"
        );
    }

    #[test]
    fn without_a_licence_in_the_settings_the_imported_data_is_flagged_and_not_exported() {
        let work = tempfile::tempdir().unwrap();
        let out_file = work.path().join("parts.json");
        let out_path = out_file.to_str().unwrap();
        assert_eq!(
            call(&["import", &example("parts-small.csv"), out_path]).0,
            0
        );
        let (code, text, _) = call(&["check", out_path]);
        assert_eq!(code, 1);
        assert_eq!(text.matches("PHOENIX-CINT-006").count(), 3);
        assert_eq!(call(&["export", out_path]).0, 1);
        let (_, text, _) = call(&["list", out_path]);
        assert!(text.contains("Yageo RC0603FR-0710KL [draft] references: R1 R2\n"));
    }

    #[test]
    fn an_import_that_could_not_be_read_again_writes_nothing() {
        let work = tempfile::tempdir().unwrap();
        let config = work.path().join("small.cfg");
        fs::write(&config, "max_database_bytes = 10\n").unwrap();
        let out_file = work.path().join("parts.json");
        let small = example("parts-small.csv");
        let args = [
            "--config",
            config.to_str().unwrap(),
            "import",
            &small,
            out_file.to_str().unwrap(),
        ];
        assert_eq!(call(&args).0, 2);
        assert!(!out_file.exists());
    }

    #[test]
    fn a_csv_without_rows_and_a_part_that_is_not_there_are_said() {
        let work = tempfile::tempdir().unwrap();
        let csv = work.path().join("header.csv");
        let small = fs::read_to_string(example("parts-small.csv")).unwrap();
        fs::write(&csv, format!("{}\n", small.lines().next().unwrap())).unwrap();
        assert_eq!(call(&["check-csv", csv.to_str().unwrap()]).0, 2);

        let database = work.path().join("parts.json");
        let database = database.to_str().unwrap();
        assert_eq!(
            call(&["import", &example("parts-small.csv"), database]).0,
            0
        );
        let (code, out, err) = call(&["show", database, "Nobody", "NOPE-1"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("Nobody NOPE-1"), "{err}");
    }

    #[test]
    fn an_existing_database_is_replaced_only_with_the_explicit_order() {
        let work = tempfile::tempdir().unwrap();
        let out_file = work.path().join("parts.json");
        let out_path = out_file.to_str().unwrap();
        let small = example("parts-small.csv");
        assert_eq!(call(&["import", &small, out_path]).0, 0);
        let first = fs::read_to_string(&out_file).unwrap();
        let other = example("parts-quotes-crlf.csv");
        let (code, _, err) = call(&["import", &other, out_path]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-112"));
        assert_eq!(fs::read_to_string(&out_file).unwrap(), first);
        assert_eq!(call(&["import", &small, out_path, "--overwrite"]).0, 0);
        assert_eq!(fs::read_to_string(&out_file).unwrap(), first);
        assert_eq!(call(&["import", &other, out_path, "--overwrite"]).0, 0);
        assert_ne!(fs::read_to_string(&out_file).unwrap(), first);
    }

    #[test]
    fn a_bad_csv_lists_its_problems_with_code_and_line_and_writes_nothing() {
        let work = tempfile::tempdir().unwrap();
        let bad = work.path().join("bad.csv");
        let out_file = work.path().join("parts.json");
        let head = "reference,value,package,manufacturer,mpn,datasheet\n";
        fs::write(&bad, format!("{head}R1,1,a,M,P,\nR1,1,a,M,Q,\n,1,a,M,Q,\n")).unwrap();
        let (code, _, err) = call(&["import", bad.to_str().unwrap(), out_file.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-111 line 3:"));
        assert!(err.contains("EH3D-CINT-110 line 4:"));
        assert!(err.contains("# 2 problems, nothing was imported"));
        assert!(!out_file.exists());
        fs::write(&bad, format!("{head}R1,\"open,a,M,P,\n")).unwrap();
        let (code, _, err) = call(&["check-csv", bad.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-106 line 2:"));
        fs::write(&bad, b"reference,value\n\xFF\n").unwrap();
        let (code, _, err) = call(&["check-csv", bad.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-105 line 2:"));
    }

    #[test]
    fn the_limits_of_the_settings_file_apply_to_the_csv() {
        let work = tempfile::tempdir().unwrap();
        let cfg = work.path().join("limits.cfg");
        let small = example("parts-small.csv");
        fs::write(&cfg, "csv_max_rows = 1\n").unwrap();
        let (code, _, err) = call(&["--config", cfg.to_str().unwrap(), "check-csv", &small]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-102 line 3:"));
        fs::write(&cfg, "csv_max_bytes = 20\n").unwrap();
        let (code, _, err) = call(&["--config", cfg.to_str().unwrap(), "check-csv", &small]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-101"));
        fs::write(&cfg, "csv_max_field_bytes = 12\n").unwrap();
        let (code, _, err) = call(&["--config", cfg.to_str().unwrap(), "check-csv", &small]);
        assert_eq!(code, 2);
        assert!(err.contains("EH3D-CINT-104 line 2:"));
    }

    #[test]
    fn the_new_commands_refuse_bad_arguments_and_missing_files() {
        assert_eq!(call(&["import", "a.csv"]).0, 2);
        assert_eq!(call(&["import", "a.csv", "b.json", "--force"]).0, 2);
        assert_eq!(call(&["check-csv"]).0, 2);
        assert_eq!(call(&["list"]).0, 2);
        let (code, _, err) = call(&["check-csv", "no-such-file.csv"]);
        assert_eq!(code, 2);
        assert!(err.contains("cannot read"));
        assert_eq!(call(&["list", "no-such-file.json"]).0, 2);
    }

    #[test]
    fn a_csv_cut_down_to_its_header_does_not_replace_a_database() {
        let work = tempfile::tempdir().unwrap();
        let csv = work.path().join("parts.csv");
        let database = work.path().join("db.json");
        std::fs::write(&csv, "reference,value,package,manufacturer,mpn,datasheet\n").unwrap();
        std::fs::write(&database, "kept").unwrap();
        let args: Vec<String> = [
            "import",
            csv.to_str().unwrap(),
            database.to_str().unwrap(),
            "--overwrite",
        ]
        .iter()
        .map(|a| a.to_string())
        .collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(crate::cli::run(&args, &mut out, &mut err), 2);
        assert_eq!(std::fs::read_to_string(&database).unwrap(), "kept");
        assert!(String::from_utf8(err).unwrap().contains("no data rows"));
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let db = file(
            "db.json",
            r#"{"components":[{"manufacturer":"Acme\nforged","part_number":"X\r1\u2028","origin":{"kind":"manual"},"fields":{"vcc\nmax":[{"value":"3.6 V","method":"transcribed","source":"a"},{"value":"5 V","method":"transcribed","source":"b"}]}}]}"#,
        );
        let (code, out, _) = call(&["check", &db]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("forged"), "{out}");
        for line in out.lines() {
            assert!(
                line.starts_with("PHOENIX-") || line.starts_with("# "),
                "{out}"
            );
        }
        let (code, out, _) = call(&["list", &db]);
        assert_eq!(code, 0, "{out}");
        assert_eq!(out.lines().count(), 2, "{out}");
        let parts = file(
            "parts.csv",
            "Reference,Value,Package,Manufacturer,MPN,Datasheet,\"x\nforged\"\n",
        );
        let (code, _, err) = call(&["check-csv", &parts]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains("forged"), "{err}");
        for line in err.lines() {
            assert!(
                line.starts_with("EH3D-CINT-") || line.starts_with("# "),
                "{err}"
            );
        }
        let unknown = file("unknown.json", r#"{"x\nforged\u2028":1}"#);
        let (code, _, err) = call(&["check", &unknown]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
    }
}

#[cfg(test)]
mod output_and_input_tests {
    use super::*;

    /// A writer whose writes fail, as a full disk or a closed pipe.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "closed",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every byte and fails only when it is flushed.
    struct FailsOnFlush(Vec<u8>);

    impl Write for FailsOnFlush {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("no room"))
        }
    }

    #[test]
    fn a_write_that_fails_is_kept_and_the_later_ones_fail_too() {
        let mut sink = Broken;
        let mut out = CheckedOut::new(&mut sink);
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut::new(&mut sink);
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut::new(&mut fine);
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // --help and -h are not a wrong use: the usage goes to the normal output
        for flag in ["--help", "-h"] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run(&[flag.to_string()], &mut out, &mut err), 0, "{flag}");
            assert!(!out.is_empty() && err.is_empty(), "{flag}");
        }
        // whatever the command prints, nothing of it can be written: the exit is never 0 or 1 with a result cut short
        let mut err = Vec::new();
        let code = run(
            &["--help".to_string()],
            &mut FailsOnFlush(Vec::new()),
            &mut err,
        );
        assert_eq!(code, 2);
    }
}
