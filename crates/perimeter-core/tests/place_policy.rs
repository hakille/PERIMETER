//! Politique de lieu signée + non-honneur déclaré + `allow` durci,
//! via l'API publique de `perimeter-core`
//! (`docs/specs/SPEC-PLACE-POLICY.md`, vague anti-abus 2026-12-14).

use perimeter_core::{
    check_place_policy, FlagPolicy, HonourLevel, PlaceFlagPolicies, PlacePolicy, PROTOCOL_FLOOR_ID,
};

const NOW: u64 = 1_798_761_600;

fn policy_json(flags: &str) -> String {
    format!(
        "{{\"version\":\"PERIMETER-PLACE-1\",\"place_id\":\"cafe-exemple\",\
         \"place_public_key\":\"{}\",\"policy_seq\":1,\"issued_at\":{NOW},\
         \"expires_at\":{},\"floor\":\"{PROTOCOL_FLOOR_ID}\",\"flags\":{flags},\
         \"requires_allow_for_entry\":false,\"signature\":null}}",
        "09".repeat(32),
        NOW + 7 * 24 * 3600
    )
}

#[test]
fn public_api_warn_only_policy_is_declared_never_labelled() {
    let warn_only = policy_json(
        "{\"no-face\":\"warn-only\",\"no-voice\":\"warn-only\",\
         \"no-identify\":\"honour\",\"no-retain\":\"honour\"}",
    );
    let policy = PlacePolicy::from_json(&warn_only).expect("politique warn-only parsable");
    assert_eq!(policy.flags.no_face, FlagPolicy::WarnOnly);
    assert_eq!(policy.honour_level(), HonourLevel::DeclaredPartial);
    let check = check_place_policy(&policy, NOW + 60, &[], None).expect("check");
    assert!(!check.may_use_perimeter_label);
    assert!(check
        .warnings
        .iter()
        .any(|w| w.code() == "flag-warn-only:no-face"));

    let honour_all = policy_json(
        "{\"no-face\":\"honour\",\"no-voice\":\"honour\",\
         \"no-identify\":\"honour\",\"no-retain\":\"honour\"}",
    );
    let policy = PlacePolicy::from_json(&honour_all).expect("politique conforme parsable");
    assert_eq!(policy.flags, PlaceFlagPolicies::honour_all());
    assert_eq!(policy.honour_level(), HonourLevel::Conforming);
    // Non signée : niveau conforme déclaré, étiquette refusée.
    let check = check_place_policy(&policy, NOW + 60, &[], None).expect("check");
    assert!(!check.signature_valid);
    assert!(!check.may_use_perimeter_label);
}
