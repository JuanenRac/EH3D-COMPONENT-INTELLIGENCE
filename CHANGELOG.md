# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.1] - Safer exports and imports

**Export:** what tells about the design is left out unless asked for, and a record marked verified that something contradicts is refused.

**Database:** its format is written in the file, two commands do not change it at once, and an import keeps where each value comes from.

- **`export` leaves out what tells about the design (fix, changes what is written):** reference designators, links to libraries and names of imported files; `export_keeps_design = yes` keeps them. `export_unproven_as_draft = yes` sends a contradicted verified record as a draft instead of refusing.
- **The database file says its format:** `"format": 1`. A file without it is still read; a newer number is named as newer. An earlier version of the program refuses a file that has the key.
- **A cell with several references is several references (fix):** `C1,C2` was one reference called `C1,C2`, and a repeated `C1` was not seen.
- **Two commands do not change one database at once (fix):** `import --merge` and `link` hold a lock file; a database that is a symbolic link stays a link.
- The warning of `show` about a part with several records speaks the language of the system.
- **A change of documents only runs the tests (fix),** and stale statements of the documents and of the translations are corrected; the example with semicolons no longer holds an impossible value.

- **`export` no longer hands out a record marked verified that something contradicts (fix):** a conflict, a pending field, an inferred value, a missing source or an unverified link refuses the export; the other findings of `check` go to the error output.
- `export <database.json> <file>` writes a new file itself, so that a shell redirection cannot damage characters such as the ohm sign.
- **`import --merge` keeps where a value comes from (fix):** the same value from another method or source is added beside the one that was there.
- `check` reports an observation without a value and two field names that differ only in letter case or spaces; `link` refuses a part that has two records, and `show` says when there are more.
- A list of import problems cut at `csv_max_issues` is no longer presented as the total.

- **`import` does not write a database it could not read again (fix):** a large list replaced the file with one that every other command refused.
- **A point that may separate thousands is not read as a decimal (fix):** `4.700 ohm` and `4.7 ohm` stay two values with the numeric comparison on.
- `check-csv` of a file without data rows ends with code 2, as `import` does, and `show` says when the part is not in the database.

- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

## [0.1.0] - Fixes and improvements

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.
- **A component points to its symbols and footprints:** `link` records a symbol or a footprint of an existing EAGLE or KiCad library, named as in the `phoenix-libindex/1` index that `phoenix libindex` writes, with the hash of its content and never marked verified; `check-links` finds an item that is gone (`PHOENIX-CINT-008`) or changed (`009`), more pins than pads (`010`) and tells the findings of the design tool about the drawing (`011`, a warning). The sentences are in the eight languages (`--lang`). A verified record is never changed, a record marked verified with a link that is not is a finding, and a record without links is written as before. New settings `max_index_bytes` and `max_links`. Tried on an index of two files written by hand, never on a real collection; the index does not say which pin goes to which pad.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.

## [0.0.9] - Shared command kit, one lint block and refreshed documents

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output and the text of a file printed on one line come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.0.8] - Files are read with their size limit held, and a result that cannot be written is told, and two sources that wrote the same value in two ways can stop being a conflict

- **Two sources that wrote the same value in two ways are not a conflict, when the new setting says so:** with `compare_values_numerically` on (off by default, so the text is compared as before), values that are the same number with the same base unit count as one: `3.3 V`, `3,3 V` and `3300 mV`; `4.7 kohm` and `4700 ohm`. The units are V, A, W, ohm (also the two signs of the ohm), F, H, Hz, s and m with a prefix from p to G. A comma that may be a thousands separator (`1,000`; not `0,001`, a number that starts with a zero is never grouped), a value with other text around it and a value with a unit that is not known are not read and are compared as text, so a doubtful value may show a conflict that is not one but never hides one that is. The only tolerance is the error of the arithmetic (a relative `1e-9`): `3.3 V` and `3.30001 V` are different. The message of the conflict lists each different value once.
- **15 more tests** of the Rust code for the above, among them a seeded campaign that writes the same number with another prefix and checks that it is the same, and a hostile text that never panics and is never read as a value. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`).

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **3 more tests** of the Rust code, for the above.

- **The rule for a reserved name is the one of the suite:** the check of a file name that Windows reads as a device is `eh3d-safepath` from EH3D-COMMON (built next to this repository like the other siblings) instead of a copy of its own. Every name that was refused is still refused (a tab before the extension too), and the superscript digits of `COM` and `LPT` are refused now. 2 more tests of the Rust code compare the shared rule with the old one.

## [0.0.7] - Files with a byte order mark, devices and reserved names are handled safely

- **An import can be merged into a database that exists:** `import PARTS.csv DATABASE.json --merge` only adds. It adds the parts the database does not have and, on draft records, the values and references they did not have (a different value stays beside the old one and `check` shows the conflict). A verified record is never changed, a record whose licence is not the one of the import takes nothing, nothing is removed, and the command says what it left out and which references are now on more than one part.
- **4 more tests** of the Rust code, for the above.
- **A settings file or a database saved with a byte order mark is read:** an editor that adds the mark made the first settings key unknown and the whole database an error, while the CSV reader already accepted it. Only one mark at the start is skipped.
- **A file name that is a device name of Windows is never written:** `import` to `NUL.json`, `com1.db` and the like is refused on every system, with nothing written, before it can send the data to a device.
- **A merge compares references by letter case the same way everywhere:** a reference that differs only in the case of a letter outside ASCII (`É` and `é`) was added again on the part although the import and the report of shared references treat it as the same.
- **Only a regular file is read, and never more than the limit:** a device or a pipe reports no bytes and has no end, so the size limits of the database and of the CSV did not apply to it. It is refused with exit code 2, and a file that grows while it is read is stopped at the limit.
- **8 more tests** of the Rust code, for the above, including numbers in the settings that are not whole (`NaN`, `inf`, `1.5`, too large).

## [0.0.6] - Unknown keys and empty verified records are refused and output stays on one line

- **A key the database does not know is refused:** it was read and dropped in silence, so a mistyped `pending` let a record pass as verified and the export lost what was written. The message names the key, at every level of the file.
- **A record marked verified without any data is refused:** `check` reports it (`PHOENIX-CINT-004`) with the reason and `export` writes nothing, whatever the licence setting.
- **A CSV without data rows writes nothing:** `import --overwrite` of a file cut down to its header replaced the database with an empty one.
- **3 more tests** of the Rust code, for the above; the test that expected unknown keys to be dropped now expects the refusal.
- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the findings, the lines of `list`, the problems of a CSV and the error messages are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.5] - Repeated fields and input order no longer hide disagreements, and many more tests

- **A field written twice in the database is refused:** the last one took the place of the first in silence, so two sources that disagreed could become one and a record could pass the check.
- **The same content gives the same canonical file:** observations with the same value and source, and records with the same spelling, kept the order they were written in.
- **A JSON array is no longer read as a database:** only an object is.
- **7 more tests** of the Rust code: a database cut at every place, the canonical text read again, seeded CSV fields with every special character and seeded bytes that never stop the reader.

- **Product tests of the behaviour:** `tests/product.rs` adds 136 deterministic tests of the library and of the command line, without touching the behaviour: every limit of the settings and of the CSV reader tested at its exact edge, damaged and empty input (invalid UTF-8, lone carriage returns, unclosed quotation marks, a header alone, random bytes), the stable codes and their order, the shape of every line the command line prints and its exit codes, the canonical form of the database (idempotent and independent of the order of the input) and the seeded simulation of the exporter (each kind of damage gives its own code, recovery within the attempts).
- **Simulation mode:** add `src/simulation.rs`, a host twin of the program that exports a list of parts: a seeded exporter (the same seed gives the same file), seven injectable kinds of damage (invalid UTF-8, a missing or unknown column, a ragged line, a repeated reference, an empty part number, an unclosed quotation mark), a recovery that asks for the list again, and tests of the limit of bytes to the byte, of a list of three thousand lines, of seeded byte damage that must never panic and of the safe writing of the database file. Eleven deterministic tests cover them. The manifest now says `evidence: simulator`; nothing has run against a real export.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`CINT-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.4] - Split CI with a build cache and a pinned Rust toolchain

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The Rust jobs keep a cache of the build:** `rust.yml` uses `Swatinem/rust-cache`, pinned by its commit, after the installation of Rust, so a run that changes little does not build the dependencies again.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.

## [0.0.3] - Import of components from a CSV file stored in the project and the safe write of the database

- **Import of a CSV list of parts:** the new `import` command makes a database file from a CSV with the fixed columns `reference`, `value`, `package`, `manufacturer`, `mpn` and `datasheet`; a mandatory header, a configurable separator, quotes, UTF-8 with or without a byte order mark and LF or CRLF lines are accepted. The format is written in `docs/CSV_FORMAT.md`.
- **One component per part:** lines with the same manufacturer and part number become one component that lists all its references; the origin is the file, the observations are transcribed from it, the licence is never invented, and two different values for the same field stay side by side so that `check` reports the conflict.
- **Bounded, strict reading with stable refusals:** the CSV reader limits bytes, rows, columns, the length of a field and the number of problems listed, all in the settings file, and refuses a bad file as a whole with the codes `EH3D-CINT-101` to `EH3D-CINT-113` and the line of each problem; nothing is written when anything is wrong.
- **New commands `check-csv` and `list`:** `check-csv` reads a CSV and reports every problem without writing anything; `list` prints one line per component with its status and references.
- **Safe writing of the database file:** the file is a plain JSON file next to the project in a stable form (sorted, two-space indentation, final line feed), written whole to a temporary file and then put in place; an existing file is never replaced without `--overwrite` (`EH3D-CINT-112`). The format is written in `docs/DATABASE_FORMAT.md`.
- **Settings file with an example that cannot drift:** `Config::default_file()` gives the text of the settings with every default, and `examples/settings.cfg` is checked to be exactly that text; `.cfg` and `.csv` files keep their line endings (`-text`).
- **Examples and tests:** three small CSV files (plain, with quotes, empty fields, a byte order mark and CRLF lines, and with a semicolon separator) and 32 new tests with hand-computed values: quotes, empty fields, duplicate references, byte order mark, line endings, every limit, the header, the canonical form, refusal to overwrite and the exit codes of the commands.
- **Documentation brought up to date:** the README files in eight languages, `STATUS`, `NOT_YET`, `REQUIREMENTS`, `DECISIONS` (storage in files, CSV as the first import), `THREAT_MODEL`, and the architecture and structure pictures describe what the code now does.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.

- Add the library: components identified by manufacturer and part number, the observations of every field with how they were obtained and their source, page, table, revision and date, the confidence state, the pending fields, the origin and the licence of the data.
- Find and report, with stable codes `PHOENIX-CINT-001` to `PHOENIX-CINT-007`: duplicate identities, observations without a source, sources that disagree, records marked verified while something is pending, records without an origin, records without a licence and malformed records.
- Add the command line (`check`, `show`, `export`) and a settings file; exporting is refused while a record has no licence.
- Run format, lints and tests of the Rust code on Linux and Windows in the CI.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
