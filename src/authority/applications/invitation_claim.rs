use ankurah::Component;
use ankurah_commons::envelope::EnvelopeComponent;

use super::InvitationSecret;
use crate::name::Name;

/// Claims a station's one-time pairing invitation for the connecting application.
/// The station validates that the invitation is open and unexpired, then records the
/// application's principal, key ownership and grant. Claiming an invitation does not
/// establish authority for any other key. The secret is omitted from debug output.
#[derive(Component, EnvelopeComponent, Debug, Clone, PartialEq)]
#[component(mint = "invitation_claim.evpack")]
#[component(no_ffi)]
#[envelope(must_understand)]
pub struct InvitationClaim {
    pub secret: InvitationSecret,
    /// What the computer calls itself, such as "Front desk Mac": the name under which the station
    /// lists it. It proves nothing, so the station's person was told, as they made the invitation,
    /// that the first computer to claim it gets what it offers.
    #[active_type(LWW)]
    pub name: Name,
}

#[cfg(test)]
mod tests {
    use super::*;

    // A log that formats a claim holds no secret that would claim an invitation still open.
    #[test]
    fn a_claim_formats_without_its_secret() {
        let claim = InvitationClaim { secret: InvitationSecret::from_bytes([0xab; 16]), name: Name::new("Front desk Mac").unwrap() };
        assert_eq!(format!("{claim:?}"), r#"InvitationClaim { secret: InvitationSecret(..), name: Name("Front desk Mac") }"#);
    }
}
