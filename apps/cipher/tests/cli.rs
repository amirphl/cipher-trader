use serde_json::Value;
use std::process::Command;

fn cipher() -> Command {
    Command::new(env!("CARGO_BIN_EXE_cipher"))
}

#[test]
fn version_and_help_expose_the_command_surface() {
    let version = cipher().arg("version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap(),
        "Cipher Trader 0.1.0-dev\n"
    );
    assert!(version.stderr.is_empty());

    let help = cipher().arg("--help").output().unwrap();
    let help_text = String::from_utf8(help.stdout).unwrap();
    assert!(help.status.success());
    assert!(help_text.contains("doctor"));
    assert!(help_text.contains("version"));
}

#[test]
fn doctor_json_is_version_two_and_contains_rust_build_metadata() {
    let output = cipher()
        .args(["doctor", "--output", "json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["schema"], "cipher-doctor/2");
    assert_eq!(document["status"], "ok");
    assert_eq!(document["product"], "Cipher Trader");
    assert_eq!(document["version"], "0.1.0-dev");
    assert_eq!(document["build"]["rust_edition"], 2024);
    assert_eq!(document["build"]["debug"], cfg!(debug_assertions));
    assert!(
        document["build"]["compiler"]
            .as_str()
            .unwrap()
            .contains("rustc")
    );
    assert!(
        document["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|check| check["name"] == "rust_edition")
    );
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains(env!("CARGO_MANIFEST_DIR"))
    );
}

#[test]
fn human_doctor_succeeds_and_invalid_invocations_fail() {
    let doctor = cipher().arg("doctor").output().unwrap();
    assert!(doctor.status.success());
    assert!(
        String::from_utf8(doctor.stdout)
            .unwrap()
            .contains("status: ok")
    );
    for arguments in [
        vec!["doctor", "--unknown"],
        vec!["doctor", "--output", "yaml"],
        vec![],
    ] {
        assert!(!cipher().args(arguments).status().unwrap().success());
    }
}

#[test]
fn config_validation_accepts_typed_toml_and_rejects_unknown_settings() {
    let file = std::env::temp_dir().join(format!("cipher-config-{}.toml", std::process::id()));
    let validate = || {
        cipher()
            .args(["config", "validate", "--file"])
            .arg(&file)
            .args(["--output", "json"])
            .output()
            .unwrap()
    };
    std::fs::write(&file, "schema_version = 1\nlog_level = 'info'\n").unwrap();
    let output = validate();
    assert!(output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["status"], "ok");
    let digest = report["digest"].as_str().unwrap();
    assert_eq!(digest.len(), 64);
    std::fs::write(&file, "log_level='info'\nschema_version=1").unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&validate().stdout).unwrap()["digest"],
        digest
    );
    for bad in [
        "log_level = 'secret-invalid-value'",
        "password = 'secret-invalid-value'",
        "schema_version = 2",
        "schema_version = 1\nschema_version = 1",
    ] {
        std::fs::write(&file, bad).unwrap();
        let failure = validate();
        assert!(!failure.status.success());
        assert!(!String::from_utf8_lossy(&failure.stderr).contains("secret-invalid-value"));
    }
    std::fs::remove_file(file).unwrap();
}
