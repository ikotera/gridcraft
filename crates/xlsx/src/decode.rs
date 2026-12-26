//! Bytes of a text file to a string. `craft-csv`'s `decode_text` reads byte order marks, UTF-8, and
//! guesses between Windows-1252 and Windows-1256; it has no Japanese code page, so a Shift_JIS
//! (Windows-31J, "CP932") file without a BOM, which is what Japanese Windows software and banks
//! write, came out as Windows-1252 mojibake. [`decode_text`] adds that one case in front of it and
//! leaves every other input to `craft-csv`.
//!
//! The Shift_JIS guess has to be conservative: a Western word such as `é` plus an ASCII letter is a
//! valid two-byte Shift_JIS character, and Arabic Windows-1256 bytes read as half-width katakana.
//! A file is read as Shift_JIS only when every byte is valid Shift_JIS (decoded with no replacement
//! character) and its two-byte characters look Japanese; see [`looks_japanese`].

use encoding_rs::SHIFT_JIS;

/// What the two-byte characters and half-width katakana of a Shift_JIS reading are made of.
#[derive(Default)]
struct Evidence {
    /// Two-byte kana, kanji, full-width forms and CJK punctuation whose first byte is 0x81 to 0x97:
    /// control codes and rare punctuation in Windows-1252, rare letters in Windows-1256, yet where
    /// every kana and the common (JIS level 1) kanji sit.
    strong: usize,
    /// Two-byte Japanese characters with a first byte of 0x98 or more (rare kanji), which Western
    /// accented letters form too (`ção`, or `é` and an ASCII letter), and symbols, Greek and
    /// Cyrillic letters that Japanese text seldom has.
    weak: usize,
    /// Two-byte characters that are none of those (user-defined area, unassigned).
    other: usize,
    /// Single-byte half-width katakana (0xA1 to 0xDF).
    half_width: usize,
    /// Of those, the ones next to an ASCII letter: an accented capital inside a Western word.
    touching_letters: usize,
    /// A byte that no Shift_JIS reading allows (0x80, 0xA0, 0xFD to 0xFF) or an invalid second byte.
    invalid: bool,
    /// Where a lone first byte cut off at the end starts (a fragment of a longer file).
    cut: Option<usize>,
}

fn is_lead(b: u8) -> bool {
    matches!(b, 0x81..=0x9F | 0xE0..=0xFC)
}

fn is_trail(b: u8) -> bool {
    matches!(b, 0x40..=0x7E | 0x80..=0xFC)
}

/// Kana, kanji (and compatibility kanji such as 﨑), enclosed and unit forms (㈱ ㌔), full-width forms and CJK punctuation.
fn is_japanese(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{30FF}' | '\u{3200}'..='\u{33FF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{FF00}'..='\u{FFEF}')
}

/// Symbols that Shift_JIS has in its first rows (arrows, math, shapes, Greek, Cyrillic, box drawing, ...).
fn is_symbol(c: char) -> bool {
    matches!(c, '\u{00A0}'..='\u{04FF}' | '\u{2000}'..='\u{2BFF}')
}

fn gather(bytes: &[u8]) -> Evidence {
    let mut e = Evidence::default();
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        match b {
            0x00..=0x7F => i += 1,
            0xA1..=0xDF => {
                e.half_width += 1;
                let next_to_letter = |at: Option<usize>| at.and_then(|j| bytes.get(j)).is_some_and(u8::is_ascii_alphabetic);
                if next_to_letter(i.checked_sub(1)) || next_to_letter(Some(i + 1)) {
                    e.touching_letters += 1;
                }
                i += 1;
            }
            _ if is_lead(b) => {
                let Some(&t) = bytes.get(i + 1) else {
                    e.cut = Some(i);
                    break;
                };
                if !is_trail(t) {
                    e.invalid = true;
                    break;
                }
                let pair = bytes.get(i..i + 2).unwrap_or_default();
                let Some(text) = SHIFT_JIS.decode_without_bom_handling_and_without_replacement(pair) else {
                    e.invalid = true;
                    break;
                };
                match text.chars().next() {
                    Some(c) if is_japanese(c) => {
                        if b <= 0x97 {
                            e.strong += 1;
                        } else {
                            e.weak += 1;
                        }
                    }
                    Some(c) if is_symbol(c) => e.weak += 1,
                    _ => e.other += 1,
                }
                i += 2;
            }
            _ => {
                e.invalid = true;
                break;
            }
        }
    }
    e
}

/// Whether the bytes read as Japanese Shift_JIS. `arabic` is whether `craft-csv` read them as
/// Windows-1256 Arabic, in which case the evidence has to be much stronger.
fn looks_japanese(e: &Evidence, arabic: bool) -> bool {
    if e.invalid {
        return false;
    }
    let double = e.strong + e.weak + e.other;
    if double > 0 {
        // Nearly every two-byte character is Japanese, there is one that Western text doesn't form,
        // and the ones it also forms don't outnumber those.
        if e.strong == 0 || e.other * 20 > double || e.weak > e.strong * 2 || (e.strong < 2 && e.weak > 0) {
            return false;
        }
        // Arabic letters mostly stand alone (half-width katakana to Shift_JIS); Japanese is mostly two bytes.
        return !arabic || (e.strong >= 2 && e.weak == 0 && e.other == 0 && e.half_width * 4 <= e.strong);
    }
    // Half-width katakana only (bank statements): every high byte is 0xA1 to 0xDF (a Western
    // lower-case accent or a common Arabic letter would be 0xE0 or more), and few touch letters.
    // A short run is Arabic if craft-csv says so; a longer one with none of the common letters
    // (ل م ن ه و ي) isn't.
    e.half_width >= 3 && e.touching_letters * 5 <= e.half_width && (!arabic || e.half_width >= 12)
}

fn decode_shift_jis(bytes: &[u8]) -> Option<String> {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) || bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return None;
    }
    // Valid UTF-8 stays UTF-8, and so does a fragment cut inside a UTF-8 character.
    if std::str::from_utf8(bytes).map_or_else(|e| e.error_len().is_none(), |_| true) {
        return None;
    }
    let e = gather(bytes);
    // `craft-csv`'s Arabic reading is only asked when the bytes would pass without it.
    if !looks_japanese(&e, false) || !looks_japanese(&e, true) && reads_as_arabic(bytes) {
        return None;
    }
    // A fragment cut inside a two-byte character (the HTML sniff reads the start of a file) loses that byte.
    let whole = e.cut.and_then(|at| bytes.get(..at)).unwrap_or(bytes);
    SHIFT_JIS.decode_without_bom_handling_and_without_replacement(whole).map(std::borrow::Cow::into_owned)
}

/// Whether `craft-csv` reads the bytes as Windows-1256 Arabic.
fn reads_as_arabic(bytes: &[u8]) -> bool {
    craft_csv::decode_text(bytes).chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c))
}

/// Decodes the bytes of a text file: like `craft_csv::decode_text` (byte order marks, UTF-8, else
/// Windows-1252 or 1256), plus Shift_JIS (Windows-31J) when there is no BOM, the bytes aren't UTF-8,
/// and they read as Japanese. See the module notes for how that is decided.
pub fn decode_text(bytes: &[u8]) -> String {
    decode_shift_jis(bytes).unwrap_or_else(|| craft_csv::decode_text(bytes))
}
