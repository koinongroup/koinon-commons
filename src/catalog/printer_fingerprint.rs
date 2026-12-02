use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;
use serde::{Deserialize, Serialize};

use crate::mime_type::MimeTypes;

/// A descriptive hint associating a driver name with printer document formats.
/// A match is not authoritative device capability information: the station uses its
/// local printer and print-system facts to decide how to submit a document.
///
/// Fingerprints are ordered; the first matching `names_driver` rule wins. They may be
/// offered in a catalog for display or test-page selection, but printing never requires
/// a remote catalog lookup. `Created` and `Closed` record their lifecycle.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[component(mint = "printer_fingerprint.evpack")]
#[component(no_ffi)]
pub struct PrinterFingerprint {
    /// What the driver's name contains, such as "LP 2844" or "ZPL".
    #[active_type(LWW)]
    pub driver: String,
    /// The formats, as MIME types, in the order a registry prefers them.
    #[active_type(LWW)]
    pub document_formats: MimeTypes,
}

/// Whether a driver's name contains `text`, as a `PrinterFingerprint` record's text is compared
/// with it: by their letters and digits alone, without regard to case, with the text beginning
/// where a word of the name begins and ending where one ends. A word is a run of letters or a run
/// of digits, so "TLP2844" and "TLP 2844" read alike, and "LP 2844" is in neither. A text with no
/// letter or digit names no driver.
pub fn names_driver(text: &str, driver: &str) -> bool {
    let text = Compared::new(text).characters;
    let driver = Compared::new(driver);
    !text.is_empty()
        && driver
            .characters
            .windows(text.len())
            .enumerate()
            .any(|(start, window)| window == text.as_slice() && driver.word_edges[start] && driver.word_edges[start + text.len()])
}

/// A name as `names_driver` reads it.
struct Compared {
    /// Its letters and digits, in lower case.
    characters: Vec<char>,
    /// For each place before, between and after `characters`, whether a word of the name ends
    /// or begins there.
    word_edges: Vec<bool>,
}

impl Compared {
    fn new(name: &str) -> Self {
        let mut characters = Vec::new();
        let mut word_edges = Vec::new();
        // Whether the last letter or digit was a digit, and whether anything else followed it.
        let mut last_was_digit = None;
        let mut parted = false;
        for character in name.chars() {
            if !character.is_alphanumeric() {
                parted = true;
                continue;
            }
            let digit = character.is_numeric();
            let begins_word = match last_was_digit {
                None => true,
                Some(was_digit) => parted || was_digit != digit,
            };
            word_edges.push(begins_word);
            // A letter that lowers into several characters is still one place of the name.
            for (index, lowered) in character.to_lowercase().enumerate() {
                if index > 0 {
                    word_edges.push(false);
                }
                characters.push(lowered);
            }
            last_was_digit = Some(digit);
            parted = false;
        }
        word_edges.push(true);
        Compared { characters, word_edges }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_found_where_words_of_the_name_begin_and_end() {
        assert!(names_driver("LP 2844", "ZDesigner LP 2844"));
        assert!(names_driver("tlp 2844", "Zebra TLP2844"), "case and spaces count for nothing");
        assert!(names_driver("Z4MPlus", "Zebra Z4M Plus"), "nor does where the spaces fall");
        assert!(!names_driver("LP 2844", "Zebra TLP 2844"), "LP is no word of TLP");
        assert!(!names_driver("LP 2844", "Zebra LP 28445"), "2844 is no word of 28445");
        assert!(!names_driver("LP 2844-Z", "LP 2844"), "a text longer than the name");
        assert!(!names_driver(" - ", "Zebra LP 2844"), "a text with no letter or digit");
    }
}
