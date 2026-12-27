use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Data confidentiality zone.
///
/// Deserializes from the zone's name only; `{ public = {} }` is not a zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", try_from = "String")]
pub enum Zone {
    Public,
    Private,
    Confidential,
}

impl Zone {
    pub fn as_str(self) -> &'static str {
        match self {
            Zone::Public => "public",
            Zone::Private => "private",
            Zone::Confidential => "confidential",
        }
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error returned when parsing an unknown zone string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneParseError {
    input: String,
}

impl fmt::Display for ZoneParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown zone: {}", self.input)
    }
}

impl std::error::Error for ZoneParseError {}

impl FromStr for Zone {
    type Err = ZoneParseError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "public" => Ok(Zone::Public),
            "private" => Ok(Zone::Private),
            "confidential" => Ok(Zone::Confidential),
            _ => Err(ZoneParseError {
                input: s.to_string(),
            }),
        }
    }
}

impl TryFrom<String> for Zone {
    type Error = ZoneParseError;

    fn try_from(s: String) -> std::result::Result<Self, Self::Error> {
        s.parse()
    }
}

/// All zones in ascending confidentiality order.
pub const ALL: [Zone; 3] = [Zone::Public, Zone::Private, Zone::Confidential];

/// Whether a requested zone is allowed by a declared set.
///
/// Fail-closed: an empty declared set allows nothing.
pub fn allows(declared: &[Zone], requested: Zone) -> bool {
    declared.contains(&requested)
}

/// Parse a comma-separated list of zones.
///
/// Each part is trimmed before parsing; the parsed token itself must be exactly
/// one of the three zone names (no aliases, no case folding). Empty input is an
/// error, and an empty or unknown part is an error naming the offending part.
pub fn parse_zones(input: &str) -> Result<Vec<Zone>> {
    if input.is_empty() {
        bail!("empty zone list");
    }
    let mut out = Vec::new();
    for raw in input.split(',') {
        let part = raw.trim();
        if part.is_empty() {
            bail!("empty zone in list: {input:?}");
        }
        let zone: Zone = part
            .parse()
            .map_err(|e: ZoneParseError| anyhow::anyhow!("{e}"))?;
        out.push(zone);
    }
    Ok(out)
}

/// One zone declaration (`zones/<zone>.toml`).
///
/// The on-disk file carries `id`, `label`, and `why`; `load_zones` overwrites
/// `id` with the file stem when the two agree (and keeps a disagreeing written
/// `id` so `validate_zones` can name both files).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneDecl {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub label: String,
    pub why: String,
}

/// Load every `*.toml` zone declaration in `dir`, keyed by file stem.
///
/// A file that writes no `id` (or an empty one) gets its stem as `id`; a file
/// whose written `id` differs from its stem keeps the written value, so
/// `validate_zones` can report the disagreement. A directory with no `.toml`
/// files is an empty map; only an unreadable directory or a parse failure is
/// an error.
pub fn load_zones(dir: &Path) -> Result<BTreeMap<String, ZoneDecl>> {
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("zone file stem")?
            .to_owned();
        let text = std::fs::read_to_string(&path)?;
        let mut z: ZoneDecl =
            toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;
        if z.id.is_empty() {
            z.id = name.clone();
        }
        out.insert(name, z);
    }
    Ok(out)
}

/// Validate loaded declarations, collecting every error.
///
/// Each `id` must parse as a `Zone`, `label` and `why` must be non-empty, and
/// no zone may be declared twice. A declaration whose written `id` disagrees
/// with its file stem is reported naming both files; that disagreement is
/// also how a duplicate declaration is reachable through the loader (two
/// files cannot share a stem, but a second file can write the first file's
/// zone as its `id`).
pub fn validate_zones(zones: &BTreeMap<String, ZoneDecl>) -> Result<()> {
    let mut errors = Vec::new();
    let mut seen: BTreeMap<Zone, &str> = BTreeMap::new();
    for (stem, decl) in zones {
        let id = if decl.id.is_empty() {
            stem.as_str()
        } else {
            decl.id.as_str()
        };
        if !decl.id.is_empty() && decl.id != *stem {
            errors.push(format!(
                "zone {stem}: file {stem}.toml declares id {id:?} but is named {stem}.toml; id must match the file stem"
            ));
        }
        match Zone::from_str(id) {
            Ok(zone) => {
                if let Some(other) = seen.insert(zone, stem.as_str()) {
                    errors.push(format!(
                        "zone {id}: duplicate zone {zone} declared by {other}.toml and {stem}.toml"
                    ));
                }
            }
            Err(e) => {
                errors.push(format!("zone {id}: {e}"));
                continue;
            }
        }
        if decl.label.trim().is_empty() {
            errors.push(format!("zone {id}: label must not be empty"));
        }
        if decl.why.trim().is_empty() {
            errors.push(format!("zone {id}: why must not be empty"));
        }
    }
    if !errors.is_empty() {
        bail!("{}", errors.join("\n"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
    struct Wrapper {
        zone: Zone,
    }

    #[test]
    fn serde_round_trip_all_variants() {
        let cases = [
            (Zone::Public, "public"),
            (Zone::Private, "private"),
            (Zone::Confidential, "confidential"),
        ];
        for (zone, wire) in cases {
            let ser = toml::to_string(&Wrapper { zone }).expect("serialize");
            assert_eq!(
                ser,
                format!("zone = \"{wire}\"\n"),
                "serialized form for {zone}"
            );
            let back: Wrapper = toml::from_str(&ser).expect("deserialize");
            assert_eq!(back.zone, zone);
        }
    }

    #[test]
    fn serde_rejects_other_strings() {
        for bad in ["Public", "pub", "", "internal"] {
            let doc = format!("zone = \"{bad}\"");
            let res: std::result::Result<Wrapper, _> = toml::from_str(&doc);
            assert!(res.is_err(), "expected rejection for {bad:?}");
        }
    }

    #[test]
    fn serde_rejects_the_table_form() {
        for doc in ["zone = {public={}}", "[zone.private]"] {
            let res: std::result::Result<Wrapper, _> = toml::from_str(doc);
            assert!(res.is_err(), "expected rejection for {doc:?}");
        }
        let res: std::result::Result<Zone, _> = serde_json::from_str(r#"{"public":null}"#);
        assert!(res.is_err());
    }

    #[test]
    fn ord_order_and_all() {
        assert!(Zone::Public < Zone::Private);
        assert!(Zone::Private < Zone::Confidential);
        assert_eq!(ALL, [Zone::Public, Zone::Private, Zone::Confidential]);
        let mut v = vec![Zone::Confidential, Zone::Public, Zone::Private];
        v.sort();
        assert_eq!(v, ALL);
    }

    #[test]
    fn from_str_accepts_exact_values_only() {
        assert_eq!("public".parse::<Zone>().unwrap(), Zone::Public);
        assert_eq!("private".parse::<Zone>().unwrap(), Zone::Private);
        assert_eq!("confidential".parse::<Zone>().unwrap(), Zone::Confidential);

        for bad in ["Public", "pub", "", "internal", " public"] {
            let err = bad.parse::<Zone>().unwrap_err();
            assert_eq!(err.to_string(), format!("unknown zone: {bad}"));
        }
    }

    #[test]
    fn allows_is_fail_closed() {
        assert!(allows(&[Zone::Public], Zone::Public));
        assert!(!allows(&[Zone::Public], Zone::Private));
        assert!(!allows(&[Zone::Public], Zone::Confidential));

        let both = [Zone::Public, Zone::Private];
        assert!(allows(&both, Zone::Public));
        assert!(allows(&both, Zone::Private));
        assert!(!allows(&both, Zone::Confidential));

        let empty: [Zone; 0] = [];
        assert!(!allows(&empty, Zone::Public));
        assert!(!allows(&empty, Zone::Private));
        assert!(!allows(&empty, Zone::Confidential));

        assert!(allows(&ALL, Zone::Public));
        assert!(allows(&ALL, Zone::Private));
        assert!(allows(&ALL, Zone::Confidential));
    }

    #[test]
    fn parse_zones_rules() {
        assert_eq!(parse_zones("public").unwrap(), vec![Zone::Public]);
        assert_eq!(
            parse_zones("public, private").unwrap(),
            vec![Zone::Public, Zone::Private]
        );

        let err = parse_zones("public,internal").unwrap_err().to_string();
        assert!(
            err.contains("unknown zone: internal"),
            "error names offending part: {err}"
        );

        let err = parse_zones("").unwrap_err().to_string();
        assert!(err.contains("empty zone list"), "empty input errors: {err}");
    }

    fn decl(id: &str, label: &str, why: &str) -> ZoneDecl {
        ZoneDecl {
            id: id.into(),
            label: label.into(),
            why: why.into(),
        }
    }

    #[test]
    fn validate_zones_rules() {
        let mut good = BTreeMap::new();
        good.insert("public".into(), decl("public", "Public", "p"));
        good.insert("private".into(), decl("private", "Private", "q"));
        validate_zones(&good).unwrap();

        let mut unknown = BTreeMap::new();
        unknown.insert("internal".into(), decl("internal", "Internal", "x"));
        let err = validate_zones(&unknown).unwrap_err().to_string();
        assert!(
            err.contains("zone internal: unknown zone: internal"),
            "{err}"
        );

        let mut empty_label = BTreeMap::new();
        empty_label.insert("public".into(), decl("public", " ", "x"));
        let err = validate_zones(&empty_label).unwrap_err().to_string();
        assert!(
            err.contains("zone public: label must not be empty"),
            "{err}"
        );

        let mut empty_why = BTreeMap::new();
        empty_why.insert("public".into(), decl("public", "Public", ""));
        let err = validate_zones(&empty_why).unwrap_err().to_string();
        assert!(err.contains("zone public: why must not be empty"), "{err}");

        // A file whose written id disagrees with its stem (the duplicate-zone
        // path reachable through the loader): names both files.
        let mut mismatch = BTreeMap::new();
        mismatch.insert("public".into(), decl("public", "Public", "x"));
        mismatch.insert("other".into(), decl("public", "Other", "x"));
        let err = validate_zones(&mismatch).unwrap_err().to_string();
        assert!(
            err.contains("other.toml")
                && err.contains("public.toml")
                && (err.contains("duplicate zone public") || err.contains("declares id")),
            "{err}"
        );

        // A lone file whose written id disagrees with its stem must also fail.
        let mut lone_mismatch = BTreeMap::new();
        lone_mismatch.insert("other".into(), decl("public", "Other", "x"));
        let err = validate_zones(&lone_mismatch).unwrap_err().to_string();
        assert!(err.contains("id must match the file stem"), "{err}");
    }

    #[test]
    fn display_and_as_str_match_wire_form() {
        for zone in ALL {
            assert_eq!(zone.as_str(), zone.to_string());
        }
        assert_eq!(Zone::Public.as_str(), "public");
        assert_eq!(Zone::Private.as_str(), "private");
        assert_eq!(Zone::Confidential.as_str(), "confidential");
    }
}
