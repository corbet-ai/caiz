use std::fmt;
use std::str::FromStr;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// Data confidentiality zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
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
