//! `caiz` is letter `z` of `corbet-ai`.
//!
//! Zones are the compartments an order and an account declare: `public` is the
//! default and the only zone a free account may serve. Matching is fail-closed
//! in `cai-m` (an order's zone must be declared by the chosen account); this
//! crate owns the zone type and its data, never the matching.

pub mod zone;

pub use zone::{
    ALL, Zone, ZoneDecl, ZoneParseError, allows, load_zones, parse_zones, validate_zones,
};
