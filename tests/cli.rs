use std::path::Path;
use std::process::{Command, Output};

use caiz::load_zones;

const PUBLIC: &str =
    "id = \"public\"\nlabel = \"Public\"\nwhy = \"Prompts may leave the machine.\"\n";
const PRIVATE: &str =
    "id = \"private\"\nlabel = \"Private\"\nwhy = \"Confined to declared accounts.\"\n";
const CONFIDENTIAL: &str =
    "id = \"confidential\"\nlabel = \"Confidential\"\nwhy = \"Nothing leaves the machine.\"\n";

fn run(zones: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_caiz"))
        .arg("--zones")
        .arg(zones)
        .args(args)
        .output()
        .expect("caiz must run")
}

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

fn write_fixture(dir: &Path, files: &[(&str, &str)]) {
    for (name, body) in files {
        std::fs::write(dir.join(format!("{name}.toml")), body).unwrap();
    }
}

fn three_zones() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[
            ("confidential", CONFIDENTIAL),
            ("public", PUBLIC),
            ("private", PRIVATE),
        ],
    );
    dir
}

#[test]
fn list_prints_three_rows_in_zone_order() {
    let dir = three_zones();
    let out = run(dir.path(), &["list"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "id label why");
    assert_eq!(lines.len(), 4);
    assert!(lines[1].starts_with("public "), "{text}");
    assert!(lines[2].starts_with("private "), "{text}");
    assert!(lines[3].starts_with("confidential "), "{text}");
}

#[test]
fn list_sorts_unknown_ids_after_known_zones() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[
            (
                "internal",
                "id = \"internal\"\nlabel = \"Internal\"\nwhy = \"x\"\n",
            ),
            ("public", PUBLIC),
        ],
    );
    let out = run(dir.path(), &["list"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].starts_with("public "), "{text}");
    assert!(lines[2].starts_with("internal "), "{text}");
}

#[test]
fn list_json_has_expected_keys_and_values() {
    let dir = three_zones();
    let out = run(dir.path(), &["list", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let rows: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["id"], "public");
    assert_eq!(rows[0]["label"], "Public");
    assert_eq!(rows[1]["id"], "private");
    assert_eq!(rows[2]["id"], "confidential");
    for row in rows {
        let obj = row.as_object().unwrap();
        assert_eq!(obj.len(), 3);
        for key in ["id", "label", "why"] {
            assert!(obj[key].is_string(), "{key} missing in {row}");
        }
    }
}

#[test]
fn check_passes_on_shipped_zones() {
    let zones = Path::new(env!("CARGO_MANIFEST_DIR")).join("zones");
    let out = run(&zones, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(stderr(&out).is_empty());
}

#[test]
fn check_fails_on_unknown_zone_id() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[(
            "internal",
            "id = \"internal\"\nlabel = \"Internal\"\nwhy = \"x\"\n",
        )],
    );
    let out = run(dir.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("zone internal:"), "{}", stderr(&out));
}

#[test]
fn check_fails_on_empty_label() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[("public", "id = \"public\"\nlabel = \"\"\nwhy = \"x\"\n")],
    );
    let out = run(dir.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("zone public:"), "{}", stderr(&out));
    assert!(stderr(&out).contains("label"), "{}", stderr(&out));
}

#[test]
fn check_fails_on_empty_why() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[(
            "public",
            "id = \"public\"\nlabel = \"Public\"\nwhy = \"\"\n",
        )],
    );
    let out = run(dir.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("zone public:"), "{}", stderr(&out));
    assert!(stderr(&out).contains("why"), "{}", stderr(&out));
}

#[test]
fn check_fails_when_written_id_disagrees_with_stem() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[
            ("public", PUBLIC),
            ("other", "id = \"public\"\nlabel = \"Other\"\nwhy = \"x\"\n"),
        ],
    );
    let out = run(dir.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("other.toml"), "{err}");
    assert!(err.contains("public.toml"), "{err}");

    // A lone file with no duplicate must still fail the stem-mismatch check.
    let lone = tempfile::tempdir().unwrap();
    write_fixture(
        lone.path(),
        &[("other", "id = \"public\"\nlabel = \"Other\"\nwhy = \"x\"\n")],
    );
    let out = run(lone.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("id must match the file stem"), "{err}");
}

#[test]
fn check_fails_on_unknown_field() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[(
            "public",
            "id = \"public\"\nlabel = \"Public\"\nwhy = \"x\"\nextra = 1\n",
        )],
    );
    let out = run(dir.path(), &["check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("parse"), "{}", stderr(&out));
}

#[test]
fn check_json_on_failure_is_parseable() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(
        dir.path(),
        &[(
            "internal",
            "id = \"internal\"\nlabel = \"Internal\"\nwhy = \"x\"\n",
        )],
    );
    let out = run(dir.path(), &["check", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(value["zones"], 1);
    let errors = value["errors"].as_array().unwrap();
    assert!(!errors.is_empty());
    assert!(errors[0].as_str().unwrap().contains("zone internal:"));
}

#[test]
fn check_json_on_malformed_toml_still_emits_envelope() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(dir.path(), &[("public", "label = [")]);
    let out = run(dir.path(), &["check", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    let errors = value["errors"].as_array().unwrap();
    assert!(!errors.is_empty(), "{value}");
    assert!(errors[0].as_str().unwrap().contains("parse"), "{value}");
}

#[test]
fn list_on_empty_directory_prints_only_header() {
    let dir = tempfile::tempdir().unwrap();
    let out = run(dir.path(), &["list"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "id label why\n");
}

#[test]
fn load_zones_keys_by_file_stem_and_errors_with_path() {
    let dir = tempfile::tempdir().unwrap();
    write_fixture(dir.path(), &[("public", PUBLIC), ("private", PRIVATE)]);
    let zones = load_zones(dir.path()).unwrap();
    assert_eq!(zones.len(), 2);
    assert_eq!(zones["public"].label, "Public");
    assert_eq!(zones["private"].id, "private");

    std::fs::write(dir.path().join("broken.toml"), "label = [").unwrap();
    let err = load_zones(dir.path()).unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("broken.toml"), "{msg}");
}

#[test]
fn map_prints_the_zone_or_fails_with_no_output() {
    let zones = three_zones();
    let out = run(zones.path(), &["map", "--from", "cot", "personal"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "confidential\n");
    let out = run(zones.path(), &["map", "--from", "ckg", "agents-trusted"]);
    assert_eq!(stdout(&out), "private\n");

    for (from, word) in [
        ("ckg", "personal"),
        ("cot", "secret"),
        ("ckg", "open"),
        ("cot", ""),
    ] {
        let out = run(zones.path(), &["map", "--from", from, word]);
        assert_eq!(out.status.code(), Some(1), "{from} {word:?}");
        assert_eq!(stdout(&out), "", "{from} {word:?}");
        assert!(stderr(&out).contains("zone"), "{from} {word:?}");
    }

    // The source is never assumed.
    assert_eq!(
        run(zones.path(), &["map", "personal"]).status.code(),
        Some(2)
    );
}
