use caiz::{Zone, ZoneRefusal, zone_of_ckg, zone_of_cot};

fn never(word: &str) -> Result<Zone, ZoneRefusal> {
    Err(ZoneRefusal::Never(word.to_owned()))
}

#[test]
fn ckg_public_is_public() {
    assert_eq!(zone_of_ckg("public"), Ok(Zone::Public));
}

#[test]
fn ckg_agents_trusted_is_private() {
    assert_eq!(zone_of_ckg("agents-trusted"), Ok(Zone::Private));
}

#[test]
fn ckg_private_owner_is_confidential() {
    assert_eq!(zone_of_ckg("private-owner"), Ok(Zone::Confidential));
    assert_eq!(zone_of_ckg("restricted"), Ok(Zone::Confidential));
}

#[test]
fn ckg_never_index_is_never() {
    assert_eq!(zone_of_ckg("never-index"), never("never-index"));
}

#[test]
fn ckg_personal_is_never() {
    assert_eq!(zone_of_ckg("personal"), never("personal"));
}

#[test]
fn cot_public_is_public() {
    assert_eq!(zone_of_cot("public"), Ok(Zone::Public));
}

#[test]
fn cot_internal_is_private() {
    assert_eq!(zone_of_cot("internal"), Ok(Zone::Private));
}

#[test]
fn cot_personal_is_confidential() {
    assert_eq!(zone_of_cot("personal"), Ok(Zone::Confidential));
}

#[test]
fn cot_secret_is_never() {
    assert_eq!(zone_of_cot("secret"), never("secret"));
}

#[test]
fn a_missing_or_unknown_word_is_refused() {
    for word in [
        "",
        " ",
        "Public",
        "public ",
        "private",
        "confidential",
        "open",
    ] {
        let unknown = Err(ZoneRefusal::Unknown(word.to_owned()));
        assert_eq!(zone_of_ckg(word), unknown, "ckg {word:?}");
        assert_eq!(zone_of_cot(word), unknown, "cot {word:?}");
    }
    // A word of one side is not a word of the other.
    for word in ["internal", "secret"] {
        assert!(matches!(zone_of_ckg(word), Err(ZoneRefusal::Unknown(_))));
    }
    for word in ["agents-trusted", "private-owner", "never-index"] {
        assert!(matches!(zone_of_cot(word), Err(ZoneRefusal::Unknown(_))));
    }
}

/// Every zone of `ckgz`, with the words read as that zone and what each maps to. The match
/// makes a new zone there fail this build once the pinned revision moves.
fn ckg_rows(zone: ckgz::Zone) -> Vec<(&'static str, Result<Zone, ZoneRefusal>)> {
    match zone {
        ckgz::Zone::NeverIndex => vec![("never-index", never("never-index"))],
        ckgz::Zone::PrivateOwner => vec![
            ("private-owner", Ok(Zone::Confidential)),
            ("restricted", Ok(Zone::Confidential)),
        ],
        ckgz::Zone::AgentsTrusted => vec![("agents-trusted", Ok(Zone::Private))],
        // Zones `ckgz` does not name itself: a policy file defines them.
        ckgz::Zone::Other => vec![
            ("personal", never("personal")),
            ("public", Ok(Zone::Public)),
        ],
    }
}

#[test]
fn every_word_of_ckg_is_mapped() {
    for zone in [
        ckgz::Zone::NeverIndex,
        ckgz::Zone::PrivateOwner,
        ckgz::Zone::AgentsTrusted,
        ckgz::Zone::Other,
    ] {
        for (word, mapped) in ckg_rows(zone) {
            // `ckgz` itself reads the word as this zone.
            ckgz::install(&format!("header\nf\t-\t{word}\t0\tno\n"), &[]);
            assert_eq!(ckgz::row("f").expect("row").zone, zone, "{word}");
            assert_eq!(zone_of_ckg(word), mapped, "{word}");
        }
    }
}

#[test]
fn every_word_of_the_cot_journal_is_mapped() {
    use journal::record::Sensitivity::{self, Internal, Personal, Public, Secret};
    // A new variant there fails this build once the pinned revision moves.
    let mapped = |s: Sensitivity| match s {
        Public => Ok(Zone::Public),
        Internal => Ok(Zone::Private),
        Personal => Ok(Zone::Confidential),
        Secret => never("secret"),
    };
    for sensitivity in [Public, Internal, Personal, Secret] {
        let word = serde_json::to_value(sensitivity).expect("serialize");
        let word = word.as_str().expect("a word");
        assert_eq!(zone_of_cot(word), mapped(sensitivity), "{word}");
    }
}
