use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn displays_quirky_and_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_hazard3-cli"))
        .arg("quirky")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains('▓'));
    assert!(text.contains("Thanks to use the hazard3 async ecosystem!!"));

    for args in [&["help"][..], &["help", "new"][..]] {
        let output = Command::new(env!("CARGO_BIN_EXE_hazard3-cli"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("quirky"));
        assert!(text.contains("pico2-w"));
    }
}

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

#[test]
fn generates_pico2_w_quirky_project_and_rejects_unsupported_examples() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hazard3-cli-pico2-w-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hazard3-cli"))
        .current_dir(&dir)
        .args(["new", "pico-quirky", "--chip", "pico2-w", "--example", "quirky"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("pico2-w / quirky"));
    let root = dir.join("pico-quirky");
    assert!(
        fs::read(root.join("assets/quirky.png"))
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );
    assert!(
        fs::read_to_string(root.join("Cargo.toml"))
            .unwrap()
            .contains("hazard3-st7789v")
    );
    assert!(
        fs::read_to_string(root.join("src/main.rs"))
            .unwrap()
            .contains("control.gpio_set(0, true)")
    );
    assert!(root.join(".cargo/config.toml").is_file());

    let output = Command::new(env!("CARGO_BIN_EXE_hazard3-cli"))
        .current_dir(&dir)
        .args(["new", "unsupported", "--chip", "pico2-w", "--example", "ssd1306"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!dir.join("unsupported").exists());
    fs::remove_dir_all(dir).unwrap();
}
