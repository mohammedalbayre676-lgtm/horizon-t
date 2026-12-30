use std::process::Command;

#[test]
fn import_cli_creates_owned_copy_and_exact_archive_without_changing_source() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("retail.plr");
    let root = dir.path().join("owned");
    let hex = include_str!("../../../crates/player/tests/fixtures/native-v315-prefix.hex").trim();
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    std::fs::write(&source, &bytes).unwrap();
    let inspect = Command::new(env!("CARGO_BIN_EXE_terraria_rust"))
        .args(["--inspect-player", source.to_str().unwrap()])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(inspect.status.success());
    assert!(String::from_utf8_lossy(&inspect.stdout).contains("Team: 5"));
    let result = Command::new(env!("CARGO_BIN_EXE_terraria_rust"))
        .args([
            "--import-player",
            source.to_str().unwrap(),
            "--profile-dir",
            root.to_str().unwrap(),
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report = String::from_utf8_lossy(&result.stdout);
    assert!(report.contains("Partial import") && report.contains("not applied to gameplay"));
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    let files: Vec<_> = std::fs::read_dir(root.join("players"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(files.len(), 2);
    let archive = files
        .iter()
        .find(|p| p.extension().unwrap() == "retail-source")
        .unwrap();
    assert_eq!(std::fs::read(archive).unwrap(), bytes);
    let owned = files
        .iter()
        .find(|p| p.extension().unwrap() == "plr")
        .unwrap();
    let loaded = terraria_player::save::PlayerSaveData::load_from_file(owned).unwrap();
    assert_eq!(loaded.name, "Fixture315");
    assert_eq!(loaded.inventory[0].prefix, 44);
    assert_eq!(loaded.coins[0].stack, 99);
}

#[test]
fn player_preview_cli_rejects_unknown_versions_without_writes_or_window_startup() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("future.plr");
    let mut bytes = 316u32.to_le_bytes().to_vec();
    bytes.extend_from_slice(b"relogic\x03");
    bytes.extend_from_slice(&[0; 12]);
    std::fs::write(&source, &bytes).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_terraria_rust"))
        .args(["--inspect-player", source.to_str().unwrap()])
        .current_dir(dir.path())
        .env("USERPROFILE", dir.path())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("316"));
    assert_eq!(std::fs::read(source).unwrap(), bytes);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    let missing_arg = Command::new(env!("CARGO_BIN_EXE_terraria_rust"))
        .arg("--inspect-player")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!missing_arg.status.success());
    assert!(String::from_utf8_lossy(&missing_arg.stderr).contains("requires a file path"));
    let licenses = Command::new(env!("CARGO_BIN_EXE_terraria_rust"))
        .arg("--licenses")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(licenses.status.success());
    let text = String::from_utf8_lossy(&licenses.stdout);
    assert!(text.contains("Nicola Worthington") && text.contains("Sean Kasun"));
}

#[test]
fn missing_player_argument_is_never_created_as_a_private_profile() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("missing.plr");
    let result = Command::new(env!("CARGO_BIN_EXE_terraria_rust"))
        .args(["--player", source.to_str().unwrap()])
        .current_dir(dir.path())
        .env("USERPROFILE", dir.path())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("only reads existing files"));
    assert!(!source.exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}
