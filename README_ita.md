<!-- =============================================================================
EH3D-COMPONENT-INTELLIGENCE
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_COMPONENT_INTELLIGENCE_BANNER.svg" alt="EH3D-COMPONENT-INTELLIGENCE banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-COMPONENT-INTELLIGENCE

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-COMPONENT-INTELLIGENCE: una base di dati tecnica di componenti elettronici in cui ogni valore dice da dove viene. Codice iniziale.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-270-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e una riga di comando che importano un elenco di parti da un file CSV in una base di dati JSON conservata come file accanto al progetto (`import`, `check-csv`, `list`) e che trovano ciò che non va in una base: identità duplicate, osservazioni senza fonte, fonti in disaccordo, schede segnate come verificate con qualcosa in sospeso e schede senza origine o licenza registrate; rifiutano di esportare dati senza licenza e non sostituiscono mai un file esistente senza un ordine esplicito. Tutto è provato solo su dati prodotti dai propri test e sui piccoli file di `examples/`. Una scheda può puntare ai simboli e alle impronte di librerie EAGLE e KiCad esistenti, tramite l'indice scritto da `phoenix libindex` (`link`, `check-links`, in otto lingue): mostrano cosa manca, cosa è cambiato e se ci sono più pin che piazzole. Non esistono: altri formati di importazione (solo il CSV di `docs/CSV_FORMAT.md`) e il controllo di quale pin va a quale piazzola. Una base di dati con una chiave sconosciuta viene rifiutata, e un record segnato come verificato senza alcun dato viene segnalato e non esportato. `import --merge` aggiunge un'importazione a un database esistente senza mai modificare una scheda verificata.

---

> **Stato di sicurezza funzionale e informatica:** questo repository è ai primi passi e non è un sistema di sicurezza funzionale. Nulla di quanto scritto qui sostituisce i limiti, gli interblocchi e l'arresto di emergenza della macchina e del suo controllore.

## 📋 In breve

| | |
|---|---|
| Versione | `0.1.0` |
| Maturità | Impalcatura |
| Test | 270 |
| Stack tecnologico | Rust, Python 3.10+ |
| Su hardware reale | Non ancora eseguito su hardware |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura del repository](#-struttura-del-repository) · [Progetti correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Controlli del repository | 🟡 | Il controllo del repository, quello delle immagini e i 3 test della base girano nella CI e passano. |
| Test | 🟡 | I 270 test del codice Rust e i 3 della base sono eseguiti dalla CI. Usano solo dati prodotti dai test stessi e i piccoli file di `examples/`. Includono una simulazione a seme fisso dei programmi che esportano un elenco di componenti, con guasti iniettati e ripristino. |
| Hardware reale | 🟠 | Non eseguito su nessuna macchina né scheda: nulla qui è stato provato su hardware. |
| Funzione pianificata | 🟠 | Scritto: la scheda con identità esatta, la provenienza di ogni osservazione, i conflitti, lo stato di fiducia, l'origine e la licenza, l'importazione di un elenco di parti CSV in un file JSON e i collegamenti con simboli e impronte di un indice di librerie. Non scritto: altri importatori, quale pin va a quale piazzola e i datasheet. |
| Requisiti | 🟠 | Dei 40 requisiti, 33 sono implementati, 7 a livello di prototipo e 0 pianificati; nessuno è validato e tutto è stato eseguito solo su dati prodotti dai test. |

## 🎯 Panoramica

* **Cosa esiste:** una libreria e una riga di comando, senza finestra, che leggono una base di dati JSON di componenti, la controllano (`check`), mostrano un componente con tutte le sue osservazioni (`show`), elencano i componenti (`list`) e la esportano solo se ogni scheda annota la licenza dei suoi dati (`export`); leggono anche un elenco di parti CSV in un nuovo file di base (`import`, con `check-csv` per controllare solo il file) e non sostituiscono mai un file esistente senza un ordine esplicito. Un'impostazione (`compare_values_numerically`, disattivata per impostazione predefinita) fa sì che due fonti che hanno scritto lo stesso valore in due modi (`3.3 V`, `3,3 V`, `3300 mV`) non contino come conflitto. Una scheda può essere collegata a un simbolo o a un'impronta dell'indice delle librerie dello strumento di progetto (`link`) e i collegamenti si controllano con un indice più recente (`check-links`). **Pianificato:** altri importatori e un tipo di attività del server. Un'esportazione tralascia i riferimenti dei componenti, i collegamenti alle librerie e i nomi dei file importati, salvo che le impostazioni dicano `export_keeps_design = yes`.

## 🧩 Ruolo in EH3D

EH3D-COMPONENT-INTELLIGENCE fa parte della famiglia PHOENIX della EH3D Fabrication Suite. Cosa farà, cosa non farà ancora, i suoi requisiti e le sue relazioni con altri repository sono scritti nella cartella `docs/`.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-COMPONENT-INTELLIGENCE: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>

Come si incastrano le parti di questo repository: chi lo usa, che cosa contiene e da che cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata rispetto al codice.

## 🚀 Avvio rapido

Servono Python 3.10 o successivo per i controlli e una toolchain Rust per il codice. Il repository EH3D-COMMON deve essere clonato accanto a questo: i crate condivisi vengono presi da lì tramite percorso.

```bash
cargo build --release
cargo test
cargo run -- check <database.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Test

Il codice ha 270 test (`cargo test`) e la base ne ha 3 (`python -I -m unittest discover -s tools -p "test_*.py"`); tutti passano su un computer. La CI esegue il controllo del repository, quello delle immagini, i test della base e, per il codice Rust, il controllo del formato, clippy con gli avvisi trattati come errori e i test su Linux e Windows.

## 🏗️ Compilazione e rilascio

La versione sta nel file `VERSION` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la libreria e il programma `eh3d-component-intelligence`; le versioni vengono pubblicate su GitHub.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-COMPONENT-INTELLIGENCE" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-COMPONENT-INTELLIGENCE/
├── docs/
│   ├── architecture.json structure.json         i dati delle due immagini
│   ├── SCOPE.md REQUIREMENTS.md                 l'ambito e il registro dei requisiti con il test di ciascuno
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relazioni con altri repository e modello delle minacce
│   ├── DECISIONS.md STATUS.md                   decisioni applicabili qui e stato onesto
│   ├── NOT_YET.md RULES.md                      idee per dopo e regole per scrivere il codice
│   ├── CSV_FORMAT.md DATABASE_FORMAT.md         i formati di file: il CSV da importare e la base JSON
│   └── adr/                                     i registri delle decisioni accettate
├── AGENTS.md                                    regole per chi modifica il repository
├── src/                                         la libreria e la riga di comando
├── tests/                                       il test che mantiene vero il registro dei requisiti
├── examples/                                    esempi: CSV, impostazioni e indice
├── Cargo.toml Cargo.lock deny.toml              pacchetto Rust e politica delle dipendenze
├── rust-toolchain.toml                          la toolchain Rust fissata
├── tools/                                       il controllo del repository, i suoi test e gli strumenti delle immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e della dashboard, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── VERSION                                      la versione del repository
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* Codice iniziale: provato solo su dati dei propri test e sui piccoli file di `examples/`; l'unico formato di importazione è l'elenco di parti CSV, i collegamenti alle librerie sono stati provati con un indice di due file scritti a mano, e l'indice non dice quale pin del simbolo va a quale piazzola.

**Prossimi passi**

* Altri importatori, quale pin del simbolo va su quale piazzola e i fogli tecnici (vedi `docs/NOT_YET.md`), e una prova sull'elenco componenti di un progetto reale.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): la mappa della suite, la sua architettura, le convenzioni e i controlli condivisi
* Relazioni pianificate, non ancora costruite (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB): vedi [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentazione

* [Le convenzioni della suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registro delle modifiche](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.

## 🤝 Contribuire e comunità

* Prima di una pull request esegui `python -I tools/ci_validate.py` e i test della base: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnala una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
