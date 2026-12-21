use cai_z::{ALL, Zone, allows, parse_zones};

/// The 10 shipped account `zones` values, copied as literals (never read from
/// another repository at test time). This pins that the zone type parses the
/// real shipped data unchanged.
#[test]
fn shipped_account_zones_parse_unchanged() {
    // local-main
    assert_eq!(
        parse_zones("public, private, confidential").unwrap(),
        vec![Zone::Public, Zone::Private, Zone::Confidential]
    );

    // claude-main, claude-notebook, codex-main, google-main, google-pilot
    for literal in [
        "public, private", // claude-main
        "public, private", // claude-notebook
        "public, private", // codex-main
        "public, private", // google-main
        "public, private", // google-pilot
    ] {
        assert_eq!(
            parse_zones(literal).unwrap(),
            vec![Zone::Public, Zone::Private],
            "literal {literal:?}"
        );
    }

    // freellmapi-main, longcat-free, modelscope-free, opencode-go-main
    for literal in [
        "public", // freellmapi-main
        "public", // longcat-free
        "public", // modelscope-free
        "public", // opencode-go-main
    ] {
        assert_eq!(
            parse_zones(literal).unwrap(),
            vec![Zone::Public],
            "literal {literal:?}"
        );
    }
}

/// Explicit per-account mapping (the same data, named) so a mismatch points at
/// the account.
#[test]
fn shipped_account_zones_named() {
    let cases: &[(&str, &str, &[Zone])] = &[
        (
            "local-main",
            "public, private, confidential",
            &[Zone::Public, Zone::Private, Zone::Confidential],
        ),
        (
            "claude-main",
            "public, private",
            &[Zone::Public, Zone::Private],
        ),
        (
            "claude-notebook",
            "public, private",
            &[Zone::Public, Zone::Private],
        ),
        (
            "codex-main",
            "public, private",
            &[Zone::Public, Zone::Private],
        ),
        (
            "google-main",
            "public, private",
            &[Zone::Public, Zone::Private],
        ),
        (
            "google-pilot",
            "public, private",
            &[Zone::Public, Zone::Private],
        ),
        ("freellmapi-main", "public", &[Zone::Public]),
        ("longcat-free", "public", &[Zone::Public]),
        ("modelscope-free", "public", &[Zone::Public]),
        ("opencode-go-main", "public", &[Zone::Public]),
    ];
    assert_eq!(cases.len(), 10, "expected 10 shipped accounts");
    for (account, literal, expected) in cases {
        let parsed = parse_zones(literal).unwrap_or_else(|e| panic!("{account}: {e}"));
        assert_eq!(&parsed, expected, "account {account}");
    }
}

#[test]
fn allows_matches_shipped_expectations() {
    // free/public-only accounts serve public only
    let public_only = parse_zones("public").unwrap();
    assert!(allows(&public_only, Zone::Public));
    assert!(!allows(&public_only, Zone::Private));
    assert!(!allows(&public_only, Zone::Confidential));

    // subscription accounts serve public + private
    let sub = parse_zones("public, private").unwrap();
    assert!(allows(&sub, Zone::Public));
    assert!(allows(&sub, Zone::Private));
    assert!(!allows(&sub, Zone::Confidential));

    // local-main serves all three
    let local = parse_zones("public, private, confidential").unwrap();
    for z in ALL {
        assert!(allows(&local, z), "local-main must allow {z}");
    }
}
