// =============================================================================
// EH3D-COMPONENT-INTELLIGENCE - src/words.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sentences of the commands about links, in the eight languages of the suite (English, Spanish, German, French, Italian, Japanese,
//! Chinese and Portuguese of Portugal). Codes, names and file paths are never translated.

use eh3d_i18n::{fill, Lang, COUNT};

/// A sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    /// The item is not in the index.
    Missing,
    /// The link records no hash.
    NoHash,
    /// The content of the item is not the recorded one.
    Changed,
    /// More pins than pads.
    PinsExceedPads,
    /// The design tool reported findings about the drawing.
    DrawingFindings,
    /// No such record.
    NoRecord,
    /// The record is verified.
    RecordVerified,
    /// Several items of one name.
    Ambiguous,
    /// Too many links.
    Full,
    /// A link was added.
    Added,
    /// A link was updated.
    Updated,
    /// Nothing changed.
    Unchanged,
    /// The count at the end of a check.
    Summary,
    /// Several records of one part.
    DuplicateRecord,
    /// `show` of a part with several records.
    ShowFirst,
}

/// Every sentence, in the order of the table.
pub const ALL: [Msg; 15] = [
    Msg::Missing,
    Msg::NoHash,
    Msg::Changed,
    Msg::PinsExceedPads,
    Msg::DrawingFindings,
    Msg::NoRecord,
    Msg::RecordVerified,
    Msg::Ambiguous,
    Msg::Full,
    Msg::Added,
    Msg::Updated,
    Msg::Unchanged,
    Msg::Summary,
    Msg::DuplicateRecord,
    Msg::ShowFirst,
];

/// The table, one line of eight texts for each sentence of [`ALL`].
pub const TABLE: [[&str; COUNT]; 15] = [
    [
        "the library index has no such item",
        "el índice de bibliotecas no tiene ese elemento",
        "der Bibliotheksindex enthält dieses Element nicht",
        "l'index des bibliothèques ne contient pas cet élément",
        "l'indice delle librerie non contiene questo elemento",
        "ライブラリ索引にこの項目はありません",
        "库索引中没有该项目",
        "o índice de bibliotecas não tem esse elemento",
    ],
    [
        "the link records no hash, so a change of the drawing cannot be seen",
        "el enlace no guarda ningún hash, así que no se puede ver si el dibujo cambia",
        "die Verknüpfung speichert keinen Hash, eine Änderung der Zeichnung ist nicht erkennbar",
        "le lien n'enregistre aucun hachage, un changement du dessin ne peut pas être vu",
        "il collegamento non registra alcun hash, quindi una modifica del disegno non si vede",
        "リンクにハッシュがないため、図形の変更を検出できません",
        "链接未记录哈希值，无法发现图形的改动",
        "a ligação não guarda nenhum hash, por isso não se vê se o desenho mudar",
    ],
    [
        "the drawing is not the one that was linked: check it and link it again",
        "el dibujo no es el que se enlazó: revísalo y vuelve a enlazarlo",
        "die Zeichnung ist nicht die verknüpfte: prüfen und neu verknüpfen",
        "le dessin n'est pas celui qui a été lié : vérifiez-le et liez-le à nouveau",
        "il disegno non è quello collegato: controllarlo e collegarlo di nuovo",
        "図形はリンクした時のものではありません。確認してリンクし直してください",
        "图形与链接时的不一致：请检查后重新链接",
        "o desenho não é o que foi ligado: verifique-o e volte a ligá-lo",
    ],
    [
        "the symbols have {0} pins and this footprint only {1} pads",
        "los símbolos tienen {0} pines y esta huella solo {1} pads",
        "die Symbole haben {0} Pins, dieses Footprint nur {1} Pads",
        "les symboles ont {0} broches et cette empreinte seulement {1} pastilles",
        "i simboli hanno {0} pin e questa impronta solo {1} piazzole",
        "シンボルのピンは {0} 本ですが、このフットプリントのパッドは {1} 個だけです",
        "符号有 {0} 个引脚，而该封装只有 {1} 个焊盘",
        "os símbolos têm {0} pinos e esta pegada apenas {1} pads",
    ],
    [
        "the design tool reports findings about this drawing: {0}",
        "la herramienta de diseño informa de hallazgos en este dibujo: {0}",
        "das Entwurfswerkzeug meldet Befunde zu dieser Zeichnung: {0}",
        "l'outil de conception signale des constats sur ce dessin : {0}",
        "lo strumento di progettazione segnala rilievi su questo disegno: {0}",
        "設計ツールがこの図形の指摘を報告しています: {0}",
        "设计工具报告了该图形的问题：{0}",
        "a ferramenta de desenho comunica observações sobre este desenho: {0}",
    ],
    [
        "no record has this manufacturer and part number",
        "ningún registro tiene ese fabricante y referencia",
        "kein Datensatz hat diesen Hersteller und diese Teilenummer",
        "aucune fiche n'a ce fabricant et cette référence",
        "nessuna scheda ha questo produttore e codice",
        "このメーカーと型番のレコードはありません",
        "没有该制造商和型号的记录",
        "nenhum registo tem este fabricante e referência",
    ],
    [
        "the record is verified and is never changed by a command",
        "el registro está verificado y ningún comando lo cambia",
        "der Datensatz ist geprüft und wird von keinem Befehl geändert",
        "la fiche est vérifiée et aucune commande ne la modifie",
        "la scheda è verificata e nessun comando la modifica",
        "レコードは検証済みのため、コマンドでは変更しません",
        "记录已核实，任何命令都不会修改它",
        "o registo está verificado e nenhum comando o altera",
    ],
    [
        "the library has several items of this name with different content",
        "la biblioteca tiene varios elementos con ese nombre y distinto contenido",
        "die Bibliothek hat mehrere Elemente dieses Namens mit verschiedenem Inhalt",
        "la bibliothèque a plusieurs éléments de ce nom au contenu différent",
        "la libreria ha più elementi con questo nome e contenuto diverso",
        "ライブラリに同名で内容の異なる項目が複数あります",
        "库中有多个同名但内容不同的项目",
        "a biblioteca tem vários elementos com este nome e conteúdo diferente",
    ],
    [
        "the record already holds as many links as the settings allow",
        "el registro ya tiene tantos enlaces como permiten los ajustes",
        "der Datensatz hat bereits so viele Verknüpfungen, wie die Einstellungen erlauben",
        "la fiche contient déjà autant de liens que les réglages le permettent",
        "la scheda ha già tutti i collegamenti consentiti dalle impostazioni",
        "レコードのリンク数は設定の上限に達しています",
        "该记录的链接数已达到设置上限",
        "o registo já tem tantas ligações quantas as definições permitem",
    ],
    [
        "link added, not verified",
        "enlace añadido, sin verificar",
        "Verknüpfung hinzugefügt, nicht geprüft",
        "lien ajouté, non vérifié",
        "collegamento aggiunto, non verificato",
        "リンクを追加しました（未検証）",
        "已添加链接（未核实）",
        "ligação adicionada, por verificar",
    ],
    [
        "link updated to the current drawing, not verified",
        "enlace actualizado al dibujo actual, sin verificar",
        "Verknüpfung auf die aktuelle Zeichnung aktualisiert, nicht geprüft",
        "lien mis à jour vers le dessin actuel, non vérifié",
        "collegamento aggiornato al disegno attuale, non verificato",
        "現在の図形にリンクを更新しました（未検証）",
        "链接已更新为当前图形（未核实）",
        "ligação atualizada para o desenho atual, por verificar",
    ],
    [
        "the link was already there; nothing was written",
        "el enlace ya estaba; no se ha escrito nada",
        "die Verknüpfung war schon vorhanden; nichts wurde geschrieben",
        "le lien existait déjà ; rien n'a été écrit",
        "il collegamento esisteva già; non è stato scritto nulla",
        "リンクは既にあります。何も書き込んでいません",
        "链接已存在，未写入任何内容",
        "a ligação já existia; nada foi escrito",
    ],
    [
        "{0} links checked, {1} problems, {2} warnings",
        "{0} enlaces revisados, {1} problemas, {2} avisos",
        "{0} Verknüpfungen geprüft, {1} Probleme, {2} Warnungen",
        "{0} liens contrôlés, {1} problèmes, {2} avertissements",
        "{0} collegamenti controllati, {1} problemi, {2} avvisi",
        "確認したリンク {0} 件、問題 {1} 件、警告 {2} 件",
        "已检查 {0} 个链接，{1} 个问题，{2} 个警告",
        "{0} ligações verificadas, {1} problemas, {2} avisos",
    ],
    [
        "several records have this manufacturer and part number: join them by hand first",
        "varios registros tienen ese fabricante y referencia: únalos antes a mano",
        "mehrere Datensätze haben diesen Hersteller und diese Teilenummer: erst von Hand zusammenführen",
        "plusieurs fiches ont ce fabricant et cette référence : réunissez-les d'abord à la main",
        "più schede hanno questo produttore e codice: prima unirle a mano",
        "このメーカーと型番のレコードが複数あります。先に手作業でまとめてください",
        "有多条记录使用该制造商和型号：请先手工合并",
        "vários registos têm este fabricante e referência: junte-os primeiro à mão",
    ],
    [
        "warning: {0} records have this manufacturer and part number, this is the first",
        "aviso: {0} registros tienen ese fabricante y referencia, este es el primero",
        "Warnung: {0} Datensätze haben diesen Hersteller und diese Teilenummer, dies ist der erste",
        "attention : {0} fiches ont ce fabricant et cette référence, voici la première",
        "avviso: {0} schede hanno questo produttore e codice, questa è la prima",
        "警告: このメーカーと型番のレコードが {0} 件あります。これは最初のものです",
        "警告：有 {0} 条记录使用该制造商和型号，这是第一条",
        "aviso: {0} registos têm este fabricante e referência, este é o primeiro",
    ],
];

/// The sentence in a language with its places filled.
pub fn say(message: Msg, lang: Lang, values: &[&str]) -> String {
    // the table has the order of `ALL`, which is the order of the variants
    fill(lang.pick(&TABLE[message as usize]), values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sentence_has_its_eight_texts_and_the_table_follows_the_list() {
        eh3d_i18n::check_table(&TABLE).unwrap();
        for (i, message) in ALL.into_iter().enumerate() {
            assert_eq!(message as usize, i);
        }
        assert_eq!(
            say(Msg::PinsExceedPads, Lang::Es, &["4", "2"]),
            "los símbolos tienen 4 pines y esta huella solo 2 pads"
        );
    }
}
