//! Public keys, by which components name stations, parties and applications: a station by its own
//! record, where an authority is honoured, whom a grant is for, and which application a
//! request is for; and by which a reader asks whether an application's key signed an envelope.

use std::fmt;

use ankurah::{property::PropertyError, value::Value, Property};
use ankurah_commons::envelope::Identity;
use ed25519_dalek::VerifyingKey;
use serde::{Deserialize, Serialize};

use crate::stored_forms::{from_lower_hex, lower_hex};

/// The public half of an Ed25519 key pair: a station's or a party's, the key of its iroh
/// endpoint, which its connection proves; or an application's, whose secret half signs for it.
/// Stored and carried as its text, its 32 bytes as 64 lower-case hexadecimal digits, as iroh
/// writes a key, so that a key has one text and two texts name the same key exactly when they
/// are equal. A text of any other shape is no key, and neither are 32 bytes that name no point of
/// the curve, since no key pair has them. In JSON, as a station's record, a node's link and a
/// registry's grant derive it, a string of its text.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PublicKey([u8; 32]);

impl PublicKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self, NotAPublicKey> {
        match VerifyingKey::from_bytes(&bytes) {
            Ok(_) => Ok(PublicKey(bytes)),
            Err(_) => Err(NotAPublicKey(lower_hex(&bytes))),
        }
    }

    /// Reads the text [`PublicKey::text`] writes, and no other.
    pub fn from_text(text: &str) -> Result<Self, NotAPublicKey> {
        let refused = || NotAPublicKey(text.to_owned());
        PublicKey::from_bytes(from_lower_hex(text).ok_or_else(refused)?).map_err(|_| refused())
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The key's text: its 32 bytes as 64 lower-case hexadecimal digits.
    pub fn text(&self) -> String {
        lower_hex(&self.0)
    }

    /// The key as Ankurah's envelope names a signer, so that a reader asks whether it signed an
    /// envelope.
    pub fn identity(&self) -> Identity {
        Identity::Ed25519(self.0)
    }
}

impl From<VerifyingKey> for PublicKey {
    fn from(key: VerifyingKey) -> Self {
        PublicKey(key.to_bytes())
    }
}

impl fmt::Display for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PublicKey").field(&self.text()).finish()
    }
}

/// Why a text, or 32 bytes, are no [`PublicKey`]: not 64 lower-case hexadecimal digits, or no
/// point of the curve. It holds the text, or the bytes' text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is no Ed25519 public key in lower-case hexadecimal")]
pub struct NotAPublicKey(pub String);

impl Property for PublicKey {
    const VALUE_TYPE: &'static str = "string";

    fn into_value(&self) -> Result<Option<Value>, PropertyError> {
        Ok(Some(Value::String(self.text())))
    }

    fn from_value(value: Option<Value>) -> Result<Self, PropertyError> {
        match value {
            Some(Value::String(text)) => {
                PublicKey::from_text(&text).map_err(|refused| PropertyError::InvalidValue { value: refused.0, ty: "PublicKey".to_owned() })
            }
            Some(other) => Err(PropertyError::InvalidVariant { given: other, ty: "PublicKey".to_owned() }),
            None => Err(PropertyError::Missing),
        }
    }
}

impl TryFrom<String> for PublicKey {
    type Error = NotAPublicKey;

    fn try_from(text: String) -> Result<Self, NotAPublicKey> {
        PublicKey::from_text(&text)
    }
}

impl From<PublicKey> for String {
    fn from(key: PublicKey) -> Self {
        key.text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    fn key(seed: u8) -> PublicKey {
        PublicKey::from(SigningKey::from_bytes(&[seed; 32]).verifying_key())
    }

    #[test]
    fn a_key_reads_back_from_its_text_and_as_stored() {
        let key = key(7);
        assert_eq!(key.text().len(), 64);
        assert_eq!(PublicKey::from_text(&key.text()), Ok(key));
        assert_eq!(PublicKey::from_value(key.into_value().unwrap()).unwrap(), key);
    }

    // The text of 32 bytes that make no point of the curve is 64 lower-case hexadecimal digits
    // all the same: a key's text in upper case, or a hash's, is no key.
    #[test]
    fn a_text_of_another_shape_or_bytes_that_make_no_point_are_no_key() {
        let text = key(7).text();
        let no_point = format!("02{}", "0".repeat(62));
        assert!(PublicKey::from_bytes(from_lower_hex(&no_point).unwrap()).is_err(), "the bytes {no_point} name a point");
        for refused in [text.to_uppercase(), text[..62].to_owned(), format!("{text}00"), no_point] {
            assert_eq!(PublicKey::from_text(&refused), Err(NotAPublicKey(refused.clone())));
            let read = PublicKey::from_value(Some(Value::String(refused.clone())));
            assert!(matches!(&read, Err(PropertyError::InvalidValue { value, .. }) if *value == refused), "{read:?}");
        }
    }

    // The JSON form a station's record and a registry's grant had before the key had a type of its
    // own, a string of the key's text, so that their JSON reads as before.
    #[test]
    fn a_key_is_a_json_string_of_its_text_and_one_of_another_shape_does_not_read() {
        let key = key(7);
        assert_eq!(serde_json::to_value(key).unwrap(), serde_json::json!(key.text()));
        assert_eq!(serde_json::from_value::<PublicKey>(serde_json::json!(key.text())).unwrap(), key);
        for refused in [serde_json::json!(key.text().to_uppercase()), serde_json::json!("station key"), serde_json::json!(7)] {
            assert!(serde_json::from_value::<PublicKey>(refused.clone()).is_err(), "{refused}");
        }
    }
}
