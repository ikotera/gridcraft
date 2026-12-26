//! Text decoding: Shift_JIS (Windows-31J) without a BOM, and that nothing else changes (R-010).

use encoding_rs::{SHIFT_JIS, WINDOWS_1252};
use gridcraft_core::{CellRef, Value};

use crate::{CsvOptions, decode_text, read_csv};

fn sjis(text: &str) -> Vec<u8> {
    let (bytes, _, lossy) = SHIFT_JIS.encode(text);
    assert!(!lossy, "not encodable: {text}");
    bytes.into_owned()
}

fn craft_reads_arabic(bytes: &[u8]) -> bool {
    craft_csv::decode_text(bytes).chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

#[test]
fn shift_jis_csv_with_kanji_kana_half_width_and_full_width() {
    let text = "氏名,金額,備考\r\n山田 太郎,1000,ﾃｽﾄ\r\nＡＢＣ１２３,200,ひらがな カタカナ\r\n";
    assert_eq!(decode_text(&sjis(text)), text);
    let wb = read_csv(&sjis(text), &CsvOptions::default()).unwrap();
    let at = |r, c| wb.sheet(0).unwrap().value(CellRef::new(r, c));
    assert_eq!(at(0, 0), Value::text("氏名"));
    assert_eq!(at(1, 0), Value::text("山田 太郎"));
    assert_eq!(at(1, 2), Value::text("ﾃｽﾄ"));
    assert_eq!(at(2, 0), Value::text("ＡＢＣ１２３"));
}

#[test]
fn short_and_single_script_shift_jis_files() {
    for text in ["ひらがな", "カタカナ,テスト\n", "東京,大阪\n", "漢字", "あ", "株式会社,入金\n", "ＡＢ"] {
        assert_eq!(decode_text(&sjis(text)), text, "{text}");
    }
    // Windows-31J additions (NEC and IBM extensions) read too.
    assert_eq!(decode_text(&sjis("①②,㈱,ⅠⅡ,髙﨑\n東京")), "①②,㈱,ⅠⅡ,髙﨑\n東京");
}

#[test]
fn half_width_katakana_only() {
    // Bank statements: half-width katakana words and ASCII digits, no other high byte.
    for text in ["ｷﾞﾝｺｳ,ﾆｭｳｷﾝ,ｱｲｳｴｵ,123\n", "ｱｲｳｴｵｶｷｸｹｺ,ｻｼｽｾｿ\n"] {
        // 12 or more of them: Japanese, whether or not craft-csv reads the bytes as Arabic.
        assert_eq!(decode_text(&sjis(text)), text);
    }
    // Shorter runs are Japanese unless craft-csv reads them as Arabic (they are the same bytes as
    // short Arabic words, with no 0xE0+ letter to tell them apart); the limit of the guess.
    for text in ["ﾖｳｷﾝ ｶﾝｼﾞ\n", "ﾃｽﾄ,ﾃｽﾄ\n", "ｷﾞﾝｺｳ\n"] {
        let bytes = sjis(text);
        let expected = if craft_reads_arabic(&bytes) { craft_csv::decode_text(&bytes) } else { text.to_string() };
        assert_eq!(decode_text(&bytes), expected, "{text}");
    }
}

#[test]
fn a_fragment_cut_inside_a_two_byte_character_still_reads() {
    let text = "氏名,金額,備考\n山田 太郎,1000,ひらがな\n";
    let bytes = sjis(text);
    // From a few characters on there is enough to tell (the HTML sniff reads 4 KiB or more).
    for cut in 12..bytes.len() {
        let got = decode_text(&bytes[..cut]);
        assert!(!got.contains('\u{FFFD}'), "cut at {cut}: {got:?}");
        assert!(text.starts_with(&got), "cut at {cut}: {got:?}");
    }
}

#[test]
fn western_windows_1252_is_not_taken_for_japanese() {
    let samples = [
        "Crème brûlée, à côté, été",
        "Größe, Übermaß, Fußgänger",
        "Café,Zoé,Éric\nRené,Élodie,Noël",
        "Ærø,Øst,Åse,Þórður,Guðrún,ÄÖÜ",
        "AÇÃO, informação, situação, Pão",
        "señor,mañana,niño\n",
        "Müller,Köln,Düsseldorf\n1 234,50 €\n",
        "é,x",
        "ÉCOLE,ÉTÉ,ÀÉ",
    ];
    for text in samples {
        let (bytes, _, _) = WINDOWS_1252.encode(text);
        assert_eq!(decode_text(&bytes), text, "{text}");
    }
}

#[test]
fn arabic_windows_1256_still_reads_as_arabic() {
    assert_eq!(decode_text(&[0xDD, 0xED, b',', 0xE3, 0xE4, b',', 0xDA, 0xE4, b'\n']), "في,من,عن\n");
    let bytes =
        [0xC7, 0xE1, 0xC7, 0xD3, 0xE3, b',', 0xC7, 0xE1, 0xDE, 0xED, 0xE3, 0xC9, b'\n', 0xE3, 0xD1, 0xCD, 0xC8, 0xC7, b' ', b'1', b'2', b'3', 0xA1];
    assert_eq!(decode_text(&bytes), "الاسم,القيمة\nمرحبا 123،");
    assert_eq!(decode_text(&[0x98, 0xCA, 0xC7, 0xC8, b' ', 0x81, 0xC7, 0xD1, 0xD3, 0xED]), "کتاب پارسي");
}

#[test]
fn utf8_and_byte_order_marks_are_untouched() {
    for text in ["氏名,金額\n山田,1000\n", "é,x", "ひらがな", "plain,ascii\n"] {
        assert_eq!(decode_text(text.as_bytes()), text);
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice(text.as_bytes());
        assert_eq!(decode_text(&bom), text);
    }
    let mut le = vec![0xFF, 0xFE];
    for u in "氏名;1".encode_utf16() {
        le.extend_from_slice(&u.to_le_bytes());
    }
    assert_eq!(decode_text(&le), "氏名;1");
    // A UTF-8 fragment cut inside a character is not Shift_JIS.
    let cut = &"氏名,金額".as_bytes()[..8];
    assert_eq!(decode_text(cut), craft_csv::decode_text(cut));
    // Bytes that are no text at all still decode.
    assert_eq!(decode_text(&[0xFF; 100]).chars().count(), 100);
    assert_eq!(decode_text(&[0x80, b'a', 0xE9]), "€aé");
}
