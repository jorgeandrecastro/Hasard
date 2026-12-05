use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn generates_quirky_project_with_image() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hazard3-cli-quirky-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hazard3-cli"))
        .current_dir(&dir)
        .args(["new", "my-quirky", "--chip", "esp32-c3", "--example", "quirky"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("esp32-c3 / quirky"));
    let root = dir.join("my-quirky");
    let image = fs::read(root.join("assets/quirky.png")).unwrap();
    assert!(image.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(
        fs::read_to_string(root.join("Cargo.toml"))
            .unwrap()
            .contains("name = \"my-quirky\"")
    );
    assert!(
        fs::read_to_string(root.join("src/main.rs"))
            .unwrap()
            .contains("assets/quirky.png")
    );
    assert!(root.join(".cargo/config.toml").is_file());
    fs::remove_dir_all(dir).unwrap();
}
