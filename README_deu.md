<!-- =============================================================================
EH3D-COMPONENT-INTELLIGENCE
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_COMPONENT_INTELLIGENCE_BANNER.svg" alt="EH3D-COMPONENT-INTELLIGENCE banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-COMPONENT-INTELLIGENCE

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-COMPONENT-INTELLIGENCE: eine technische Datenbank elektronischer Bauteile, in der jeder Wert sagt, woher er stammt. Früher Code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-270-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute tatsächlich läuft:** eine Rust-Bibliothek und eine Befehlszeile, die eine Liste von Teilen aus einer CSV-Datei in eine JSON-Datenbank importieren, die als Datei neben dem Projekt liegt (`import`, `check-csv`, `list`), und die finden, was an einer Datenbank falsch ist: doppelte Identitäten, Beobachtungen ohne Quelle, Quellen, die sich widersprechen, als geprüft markierte Einträge mit offenen Punkten und Einträge ohne erfasste Herkunft oder Lizenz; Daten ohne Lizenz exportieren sie nicht, und eine vorhandene Datei ersetzen sie nie ohne ausdrücklichen Befehl. Alles ist nur mit Daten getestet, die die eigenen Tests erzeugen, und mit den kleinen Dateien in `examples/`. Ein Datensatz kann über den Index, den `phoenix libindex` schreibt, auf Symbole und Footprints vorhandener EAGLE- und KiCad-Bibliotheken verweisen (`link`, `check-links`, in acht Sprachen): sie zeigen, was fehlt, was sich geändert hat und mehr Pins als Pads. Es fehlen: andere Importformate (nur das CSV aus `docs/CSV_FORMAT.md`) und die Prüfung, welcher Pin an welches Pad geht. Eine Datenbank mit einem unbekannten Schlüssel wird abgelehnt, und ein als geprüft markierter Datensatz ohne jegliche Daten wird gemeldet und nicht exportiert. `import --merge` fügt einen Import einer vorhandenen Datenbank hinzu, ohne je einen geprüften Datensatz zu ändern.

---

> **Stand von Sicherheit und IT-Sicherheit:** dieses Repository steht am Anfang und ist kein Sicherheitssystem (Safety). Nichts hier Geschriebenes ersetzt die Grenzen, Verriegelungen und den Not-Aus der Maschine und ihrer Steuerung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.1.1` |
| Reifegrad | Gerüst |
| Tests | 270 |
| Technologie-Stack | Rust, Python 3.10+ |
| Auf echter Hardware | Noch nicht auf Hardware ausgeführt |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Repository-Prüfungen | 🟡 | Die Repository-Prüfung, die Prüfung der Bilder und die 3 Tests der Basis laufen in der CI und bestehen. |
| Tests | 🟡 | Die 270 Tests des Rust-Codes und die 3 der Basis führt die CI aus. Sie verwenden nur Daten, die die Tests selbst erzeugen, und die kleinen Dateien in `examples/`. Dazu gehört eine Simulation mit festem Seed für die Programme, die eine Teileliste exportieren, mit eingespeisten Fehlern und Wiederherstellung. |
| Echte Hardware | 🟠 | Auf keiner Maschine und keiner Platine ausgeführt: nichts hier wurde auf Hardware ausprobiert. |
| Geplante Funktion | 🟠 | Geschrieben: der Eintrag mit exakter Identität, die Herkunft jeder Beobachtung, Konflikte, Vertrauensstatus, Herkunft und Lizenz, der Import einer CSV-Teileliste in eine JSON-Datei und die Verknüpfungen zu den Symbolen und Footprints eines Bibliotheksindex. Nicht geschrieben: andere Importer, welcher Pin an welches Pad geht, und die Datenblätter. |
| Anforderungen | 🟠 | Von den 40 Anforderungen sind 33 umgesetzt, 7 im Prototyp und 0 geplant; keine ist validiert, und alles lief bisher nur mit von den Tests erzeugten Daten. |

## 🎯 Überblick

* **Was es gibt:** eine Bibliothek und eine Befehlszeile ohne Fenster, die eine JSON-Datenbank von Bauteilen lesen, prüfen (`check`), ein Bauteil mit allen Beobachtungen anzeigen (`show`), die Bauteile auflisten (`list`) und nur dann exportieren, wenn jeder Eintrag die Lizenz seiner Daten vermerkt (`export`); außerdem lesen sie eine CSV-Teileliste in eine neue Datenbankdatei ein (`import`, mit `check-csv`, um nur die Datei zu prüfen) und ersetzen nie eine vorhandene Datei ohne ausdrücklichen Befehl. Eine Einstellung (`compare_values_numerically`, standardmäßig aus) sorgt dafür, dass zwei Quellen, die denselben Wert auf zwei Arten schrieben (`3.3 V`, `3,3 V`, `3300 mV`), nicht als Konflikt zählen. Ein Datensatz lässt sich mit einem Symbol oder Footprint aus dem Bibliotheksindex des Entwurfswerkzeugs verknüpfen (`link`), und die Verknüpfungen werden gegen einen neueren Index geprüft (`check-links`). **Geplant:** andere Importer und eine Art Server-Aufgabe. Ein Export lässt die Bauteilbezeichner, die Verknüpfungen zu Bibliotheken und die Namen der importierten Dateien weg, außer die Einstellungen sagen `export_keeps_design = yes`.

## 🧩 Rolle in EH3D

EH3D-COMPONENT-INTELLIGENCE gehört zur PHOENIX-Familie der EH3D Fabrication Suite. Was es tun wird, was es noch nicht tun wird, seine Anforderungen und seine Beziehungen zu anderen Repositories stehen im Ordner `docs/`.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-COMPONENT-INTELLIGENCE: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>

Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🚀 Schnellstart

Für die Prüfungen brauchst du Python 3.10 oder neuer, für den Code eine Rust-Toolchain. Das Repository EH3D-COMMON muss neben diesem geklont sein: die gemeinsamen Crates werden von dort über den Pfad bezogen.

```bash
cargo build --release
cargo test
cargo run -- check <database.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Tests

Der Code hat 270 Tests (`cargo test`), die Basis hat 3 (`python -I -m unittest discover -s tools -p "test_*.py"`); alle bestehen auf einem Rechner. Die CI führt die Repository-Prüfung, die Prüfung der Bilder, die Tests der Basis und für den Rust-Code die Formatprüfung, clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in der Datei `VERSION` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` baut die Bibliothek und das Programm `eh3d-component-intelligence`; Releases werden auf GitHub veröffentlicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-COMPONENT-INTELLIGENCE" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-COMPONENT-INTELLIGENCE/
├── docs/
│   ├── architecture.json structure.json         die Daten der beiden Bilder
│   ├── SCOPE.md REQUIREMENTS.md                 der Umfang und das Anforderungsregister mit dem Test jeder Anforderung
│   ├── DEPENDENCIES.md THREAT_MODEL.md          Beziehungen zu anderen Repositories und Bedrohungsmodell
│   ├── DECISIONS.md STATUS.md                   hier geltende Entscheidungen und ehrlicher Status
│   ├── NOT_YET.md RULES.md                      Ideen für später und Regeln zum Schreiben von Code
│   ├── CSV_FORMAT.md DATABASE_FORMAT.md         die Dateiformate: das CSV zum Import und die JSON-Datenbank
│   └── adr/                                     die angenommenen Entscheidungsprotokolle
├── AGENTS.md                                    Regeln für alle, die das Repository ändern
├── src/                                         die Bibliothek und die Befehlszeile
├── tests/                                       der Test, der das Anforderungsregister wahr hält
├── examples/                                    Beispiele: CSV, Einstellungen, Index
├── Cargo.toml Cargo.lock deny.toml              Rust-Paket und Richtlinie der Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── tools/                                       die Repository-Prüfung, ihre Tests und die Bild-Werkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Dashboard-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── VERSION                                      die Version des Repositorys
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Früher Code: nur mit Daten der eigenen Tests und den kleinen Dateien in `examples/` geprüft; das einzige Importformat ist die CSV-Teileliste, die Verknüpfungen zu Bibliotheken wurden nur mit einem Index aus zwei von Hand geschriebenen Dateien erprobt, und der Index sagt nicht, welcher Symbolpin an welches Pad geht.

**Als Nächstes**

* Weitere Importer, welcher Symbolpin an welches Pad geht und die Datenblätter (siehe `docs/NOT_YET.md`) sowie ein Lauf mit der Teileliste eines echten Projekts.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): die Karte der Suite, ihre Architektur, die Konventionen und die gemeinsamen Prüfungen
* Geplante Beziehungen, noch nicht gebaut (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB): siehe [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Dokumentation

* [Die Konventionen der Suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Änderungsprotokoll](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.

## 🤝 Mitwirken und Community

* Führe vor einem Pull Request `python -I tools/ci_validate.py` und die Tests der Basis aus: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Das README gibt es in acht Sprachen: Eine Textänderung wird in allen acht Dateien gemacht, und die beiden Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Melde eine Schwachstelle privat: [SECURITY.md](SECURITY.md). Fragen, Ideen und Meldungen: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
