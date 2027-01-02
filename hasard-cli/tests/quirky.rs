use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn displays_quirky_and_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .arg("quirky")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains('▓'));
    assert!(text.contains("Thanks to use the hasard async ecosystem!!"));

    for args in [&["help"][..], &["help", "new"][..]] {
        let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("quirky"));
        assert!(text.contains("pico2-w"));
        assert!(text.contains("bl616"));
        assert!(text.contains("bk7238"));
    }

    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .args(["help", "new"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Bouffalo Lab SDK"));
    assert!(text.contains("wifi-sdk-rust"));
}

#[test]
fn generates_ch32v203c8t6_ssd1306_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args([
            "new",
            "my-ch32-display",
            "--chip",
            "ch32v203c8t6",
            "--example",
            "ssd1306",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / ssd1306"));

    let root = dir.join("my-ch32-display");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-display\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(fs::read_to_string(root.join("src/main.rs")).unwrap().contains("PB6"));
    assert!(fs::read_to_string(root.join("src/main.rs")).unwrap().contains("PB7"));
    assert!(
        fs::read_to_string(root.join("memory.x"))
            .unwrap()
            .contains("0x08000000")
    );
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_ch32v203c8t6_aht10_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-aht10-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-ch32-sensor", "--chip", "ch32v203c8t6", "--example", "aht10"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / aht10"));

    let root = dir.join("my-ch32-sensor");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-sensor\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-aht10"));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-embedded-hal = \"0.5.3\""));
    assert!(manifest.contains("hasard-sync = \"0.3.2\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Aht10"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("I2cDevice"));
    assert!(main_rs.contains("OnceLock"));
    assert_eq!(main_rs.matches("oled.init()").count(), 1);
    assert!(fs::read_to_string(root.join("README.md")).unwrap().contains("AHT10"));
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let contents = fs::read_to_string(&script).unwrap();
        assert!(contents.contains("--bin aht10"));
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_ch32v203c8t6_lm75a_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-lm75a-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-ch32-temp", "--chip", "ch32v203c8t6", "--example", "lm75a"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / lm75a"));

    let root = dir.join("my-ch32-temp");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-temp\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-lm75a"));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-embedded-hal = \"0.5.3\""));
    assert!(manifest.contains("hasard-sync = \"0.3.2\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Lm75a"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("I2cDevice"));
    assert!(main_rs.contains("OnceLock"));
    assert_eq!(main_rs.matches("oled.init()").count(), 1);
    assert!(fs::read_to_string(root.join("README.md")).unwrap().contains("LM75A"));
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let contents = fs::read_to_string(&script).unwrap();
        assert!(contents.contains("--bin lm75a"));
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_ch32v203c8t6_apds9960_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-apds9960-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-ch32-prox", "--chip", "ch32v203c8t6", "--example", "apds9960"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / apds9960"));

    let root = dir.join("my-ch32-prox");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-prox\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-apds9960"));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-embedded-hal = \"0.5.3\""));
    assert!(manifest.contains("hasard-sync = \"0.3.2\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Apds9960"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("I2cDevice"));
    assert!(main_rs.contains("OnceLock"));
    assert!(main_rs.contains("read_id"));
    assert_eq!(main_rs.matches("oled.init()").count(), 1);
    assert!(
        fs::read_to_string(root.join("README.md"))
            .unwrap()
            .contains("APDS-9960")
    );
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let contents = fs::read_to_string(&script).unwrap();
        assert!(contents.contains("--bin apds9960"));
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_ch32v203c8t6_apds9930_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-apds9930-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args([
            "new",
            "my-ch32-light",
            "--chip",
            "ch32v203c8t6",
            "--example",
            "apds9930",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / apds9930"));

    let root = dir.join("my-ch32-light");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-light\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-apds9930"));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-embedded-hal = \"0.5.3\""));
    assert!(manifest.contains("hasard-sync = \"0.3.2\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Apds9930"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("I2cDevice"));
    assert!(main_rs.contains("OnceLock"));
    assert!(main_rs.contains("read_id"));
    assert_eq!(main_rs.matches("oled.init()").count(), 1);
    assert!(
        fs::read_to_string(root.join("README.md"))
            .unwrap()
            .contains("APDS-9930")
    );
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let contents = fs::read_to_string(&script).unwrap();
        assert!(contents.contains("--bin apds9930"));
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_ch32v203c8t6_vl53l0x_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-vl53l0x-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-ch32-tof", "--chip", "ch32v203c8t6", "--example", "vl53l0x"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / vl53l0x"));

    let root = dir.join("my-ch32-tof");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-tof\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-vl53l0x"));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-embedded-hal = \"0.5.3\""));
    assert!(manifest.contains("hasard-sync = \"0.3.2\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Vl53l0x"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("I2cDevice"));
    assert!(main_rs.contains("OnceLock"));
    assert!(main_rs.contains("read_id"));
    assert_eq!(main_rs.matches("oled.init()").count(), 1);
    assert!(fs::read_to_string(root.join("README.md")).unwrap().contains("VL53L0X"));
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let contents = fs::read_to_string(&script).unwrap();
        assert!(contents.contains("--bin vl53l0x"));
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_ch32v203c8t6_ld2410c_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-ch32-ld2410c-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-ch32-radar", "--chip", "ch32v203c8t6", "--example", "ld2410c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("ch32v203c8t6 / ld2410c"));

    let root = dir.join("my-ch32-radar");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-ch32-radar\""));
    assert!(manifest.contains("hasard-ch32 = { version = \"0.21.0\""));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-embedded-hal = \"0.5.3\""));
    assert!(manifest.contains("hasard-sync = \"0.3.2\""));
    assert!(manifest.contains("name = \"ld2410c\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Uart1"));
    assert!(main_rs.contains("PA9"));
    assert!(main_rs.contains("PA10"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("I2cDevice"));
    assert!(main_rs.contains("OnceLock"));
    assert!(main_rs.contains("256_000"));
    assert_eq!(main_rs.matches("oled.init()").count(), 1);
    assert!(fs::read_to_string(root.join("README.md")).unwrap().contains("LD2410C"));
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let contents = fs::read_to_string(&script).unwrap();
        assert!(contents.contains("--bin ld2410c"));
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_quirky_project_with_image() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-quirky-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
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
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("hasard-esp32-c3-hal = { version = \"0.26.0\""));
    assert!(manifest.contains("hasard-executor = { version = \"0.6.0\""));
    assert!(root.join(".cargo/config.toml").is_file());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn esp32_templates_use_current_hal() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-esp32-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for example in ["ssd1306", "gc9a01", "ld2410c", "adc1"] {
        let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
            .current_dir(&dir)
            .args(["new", example, "--chip", "esp32-c3", "--example", example])
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let manifest = fs::read_to_string(dir.join(example).join("Cargo.toml")).unwrap();
        assert!(manifest.contains("hasard-esp32-c3-hal = { version = \"0.26.0\""));
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_gc9a01_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-gc9a01-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-gc9a01", "--chip", "bl616", "--example", "gc9a01"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    let root = dir.join("my-bl616-gc9a01");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("hasard-gc9a01"));
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    assert!(manifest.contains("name = \"gc9a01\""));

    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("SoftSpi::new"));
    assert!(main_rs.contains("Gc9a01"));
    assert!(main_rs.contains("draw_quirky"));
    assert!(main_rs.contains("Hello Hasard!!"));
    assert!(main_rs.contains("Timer::after_millis"));

    assert!(
        fs::read(root.join("assets/quirky.png"))
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );
    assert!(root.join("flash.sh").is_file());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_boot_button_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-boot-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-boot", "--chip", "bl616", "--example", "boot-button"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let root = dir.join("my-bl616-boot");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    assert!(manifest.contains("name = \"boot-button\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("wait_for_interrupt"));
    assert!(main_rs.contains("InterruptMode::SyncRisingEdge"));
    assert!(main_rs.contains("Input::new(2"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_servo_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-servo-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-servo", "--chip", "bl616", "--example", "servo"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let root = dir.join("my-bl616-servo");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-bl616-servo\""));
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Pwm::new"));
    assert!(main_rs.contains("Config::servo_50hz()"));
    assert!(main_rs.contains("enable_positive(Channel::Ch0"));
    assert!(main_rs.contains("set_threshold"));
    assert!(root.join("flash.sh").is_file());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_flame_ssd1306_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-flame-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-flame", "--chip", "bl616", "--example", "flame-ssd1306"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let root = dir.join("my-bl616-flame");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-bl616-flame\""));
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("adc::configure_analog_pin"));
    assert!(main_rs.contains("Adc::new"));
    assert!(main_rs.contains("Ssd1306::new"));
    assert!(root.join("flash.sh").is_file());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_wdg_dma_ssd1306_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-wdg-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-wdg", "--chip", "bl616", "--example", "wdg-dma-ssd1306"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let root = dir.join("my-bl616-wdg");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Watchdog::steal"));
    assert!(main_rs.contains("Dma::new"));
    assert!(main_rs.contains("copy_mem"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_ld2410c_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-ld2410c-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-ld2410c", "--chip", "bl616", "--example", "ld2410c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("bl616 / ld2410c"));

    let root = dir.join("my-bl616-ld2410c");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-bl616-ld2410c\""));
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("name = \"ld2410c\""));

    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Uart0::new"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("FRAME_HEADER"));
    assert!(main_rs.contains("Timer0Driver"));
    assert!(main_rs.contains("#[hasard_executor::main"));

    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("GPIO22"));
    assert!(readme.contains("GPIO21"));
    assert!(readme.contains("GPIO14"));
    assert!(readme.contains("GPIO11"));

    assert!(root.join("build.rs").is_file());
    assert!(root.join("flash.sh").is_file());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_quirky_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-quirky", "--chip", "bl616", "--example", "quirky"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("bl616 / quirky"));

    let root = dir.join("my-bl616-quirky");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-bl616-quirky\""));
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    assert!(manifest.contains("hasard-ssd1306"));
    assert!(manifest.contains("hasard-ssd1306-sprites"));
    assert!(manifest.contains("hasard-time-driver"));
    assert!(manifest.contains("hasard-time = \"0.5.2\""));
    assert!(manifest.contains("\"i2c-irq\""));
    assert!(manifest.contains("\"time-driver\""));
    assert!(manifest.contains("platform-riscv32-e907"));
    assert!(manifest.contains("embedded-sprites-macro"));
    assert!(manifest.contains("name = \"quirky\""));

    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("assets/quirky.png"));
    assert!(main_rs.contains("I2c0::new"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("convert_rgb565"));
    assert!(main_rs.contains("Timer0Driver"));
    assert!(main_rs.contains("time_driver_impl!"));
    assert!(main_rs.contains("#[hasard_executor::main"));
    assert!(main_rs.contains("oled_task"));
    assert!(main_rs.contains("draw_i16"));
    assert!(main_rs.contains("Hello Hasard!!"));
    assert!(main_rs.contains("Timer::after_millis"));

    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("BL616"));
    assert!(readme.contains("GPIO14"));
    assert!(readme.contains("GPIO11"));
    assert!(readme.contains("0xA0000000"));
    assert!(readme.contains("Bouffalo Lab SDK"));
    assert!(readme.contains("flash.sh"));

    let memory_x = fs::read_to_string(root.join("memory.x")).unwrap();
    assert!(memory_x.contains("0xA0000000"));
    assert!(memory_x.contains("0x62FC0000"));
    assert!(root.join("build.rs").is_file());
    assert!(root.join("flash.sh").is_file());
    assert!(
        fs::read_to_string(root.join(".cargo/config.toml"))
            .unwrap()
            .contains("riscv32imafc-unknown-none-elf")
    );
    assert!(
        fs::read(root.join("assets/quirky.png"))
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );

    let flash_sh = fs::read_to_string(root.join("flash.sh")).unwrap();
    assert!(flash_sh.contains("BL_SDK_BASE"));
    assert!(flash_sh.contains("Bouffalo Lab SDK"));
    assert!(flash_sh.contains("bflb_fw_post_proc"));
    assert!(flash_sh.contains("BLFlashCommand"));
    assert!(flash_sh.contains("flash_prog_cfg.py"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        assert!(Command::new("bash").arg("-n").arg(&script).status().unwrap().success());
    }

    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "unsupported", "--chip", "bl616", "--example", "ssd1306"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("bl616 supports only the quirky, ld2410c, gc9a01, boot-button, servo, flame-ssd1306, wdg-dma-ssd1306, trng, sha256, aes128, ssd1306-counter, rtos-ssd1306-counter, rtos-hasard-smoke, rtos-sync-crypto, rtos-async-timer, rtos-executor and wifi-sdk-rust examples"));
    assert!(!dir.join("unsupported").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bl616_aes128_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bl616-aes128-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bl616-aes128", "--chip", "bl616", "--example", "aes128"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("bl616 / aes128"));

    let root = dir.join("my-bl616-aes128");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("hasard-bl61x-hal = { version = \"0.26.0\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Aes::new"));
    assert!(main_rs.contains("KeyBits::K128"));
    assert!(root.join("README.md").is_file());
    assert!(root.join("build.rs").is_file());
    assert!(root.join("memory.x").is_file());
    assert!(root.join("flash.sh").is_file());
    assert!(
        fs::read_to_string(root.join(".cargo/config.toml"))
            .unwrap()
            .contains("riscv32imafc-unknown-none-elf")
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn pico_templates_use_compatible_rp_dependencies() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-rp-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for (name, chip, example, wifi) in [
        ("pico", "pico2", "quirky", false),
        ("pico-sha256", "pico2", "sha256", false),
        ("pico-trng", "pico2", "trng", false),
        ("pico-rng", "pico2", "rng", false),
        ("pico-hmac", "pico2", "hmac-sha256", false),
        ("pico-crypto", "pico2", "crypto", false),
        ("pico-otp", "pico2", "otp-crypto", false),
        ("pico-lpi", "pico2", "low-power-idle", false),
        ("pico-mc-lpi", "pico2", "multicore-low-power", false),
        ("pico-pio-uart", "pico2", "pio-uart", false),
        ("pico-rtos", "pico2", "rtos-hasard-smoke", false),
        ("pico-w", "pico2-w", "quirky", true),
        ("pico-w-pio", "pico2-w", "quirky-pio", true),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
            .current_dir(&dir)
            .args(["new", name, "--chip", chip, "--example", example])
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let manifest = fs::read_to_string(dir.join(name).join("Cargo.toml")).unwrap();
        assert!(manifest.contains("hasard-rp = { version = \"0.15.4\""));
        if example != "rtos-hasard-smoke" {
            assert!(manifest.contains("hasard-executor = { version = \"0.6.0\""));
        }
        assert!(!manifest.contains("\"riscv\""));
        if example == "otp-crypto" {
            assert!(manifest.contains("unstable-pac"));
        }
        if example == "low-power-idle" {
            assert!(manifest.contains("low-power-idle"));
        }
        if wifi {
            assert!(manifest.contains("hasard-cyw43 = \"0.8.0\""));
            assert!(manifest.contains("hasard-cyw43-pio = \"0.11.0\""));
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_pico2_w_quirky_project_and_rejects_unsupported_examples() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-pico2-w-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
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
            .contains("hasard-st7789v")
    );
    assert!(
        fs::read_to_string(root.join("src/main.rs"))
            .unwrap()
            .contains("control.gpio_set(0, true)")
    );
    assert!(root.join(".cargo/config.toml").is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let bin = dir.join("bin");
        fs::create_dir(&bin).unwrap();
        for (name, contents) in [
            (
                "cargo",
                "#!/bin/sh\nprintf 'cargo %s\\n' \"$*\" >> \"$LOG\"\n[ \"${FAIL_BUILD:-0}\" = 0 ] || exit 1\nmkdir -p target/riscv32imac-unknown-none-elf/release\nprintf elf > target/riscv32imac-unknown-none-elf/release/quirky\n",
            ),
            (
                "picotool",
                "#!/bin/sh\nprintf 'picotool %s\\n' \"$*\" >> \"$LOG\"\nif [ \"$1\" = uf2 ]; then printf uf2 > \"$6\"; fi\n",
            ),
            ("sudo", "#!/bin/sh\n\"$@\"\n"),
        ] {
            let path = bin.join(name);
            fs::write(&path, contents).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let log = dir.join("commands.log");
        let run_script = |fail_build: bool| {
            Command::new(&script)
                .current_dir(&dir)
                .env("HOME", &dir)
                .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
                .env("LOG", &log)
                .env("FAIL_BUILD", if fail_build { "1" } else { "0" })
                .env_remove("CARGO_TARGET_DIR")
                .output()
                .unwrap()
        };
        let output = run_script(false);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let commands = fs::read_to_string(&log).unwrap();
        assert!(commands.contains("cargo build --release --target riscv32imac-unknown-none-elf --bin quirky"));
        assert!(commands.contains("picotool uf2 convert target/riscv32imac-unknown-none-elf/release/quirky -t elf quirky.uf2 --family rp2350-riscv"));
        assert!(commands.contains("picotool load quirky.uf2 -x"));

        fs::remove_file(&log).unwrap();
        let output = run_script(true);
        assert!(!output.status.success());
        assert!(!fs::read_to_string(&log).unwrap().contains("picotool"));
    }

    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "unsupported", "--chip", "pico2-w", "--example", "ssd1306"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!dir.join("unsupported").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_pico2_quirky_and_rejects_other_examples() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-pico2-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-pico2", "--chip", "pico2", "--example", "quirky"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("pico2 / quirky"));
    let root = dir.join("my-pico2");
    assert!(
        fs::read_to_string(root.join("Cargo.toml"))
            .unwrap()
            .contains("name = \"my-pico2\"")
    );
    assert!(fs::read_to_string(root.join("README.md")).unwrap().contains("GP25"));
    assert!(root.join(".cargo/config.toml").is_file());
    assert!(
        fs::read(root.join("assets/quirky.png"))
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let bin = dir.join("bin");
        fs::create_dir(&bin).unwrap();
        for (name, contents) in [
            (
                "cargo",
                "#!/bin/sh\nprintf 'cargo %s\\n' \"$*\" >> \"$LOG\"\n[ \"${FAIL_BUILD:-0}\" = 0 ] || exit 1\nmkdir -p target/riscv32imac-unknown-none-elf/release\nprintf elf > target/riscv32imac-unknown-none-elf/release/quirky\n",
            ),
            (
                "picotool",
                "#!/bin/sh\nprintf 'picotool %s\\n' \"$*\" >> \"$LOG\"\nif [ \"$1\" = uf2 ]; then printf uf2 > \"$6\"; fi\n",
            ),
            ("sudo", "#!/bin/sh\n\"$@\"\n"),
        ] {
            let path = bin.join(name);
            fs::write(&path, contents).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let log = dir.join("commands.log");
        let run_script = |fail_build: bool| {
            Command::new(&script)
                .current_dir(&dir)
                .env("HOME", &dir)
                .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
                .env("LOG", &log)
                .env("FAIL_BUILD", if fail_build { "1" } else { "0" })
                .env_remove("CARGO_TARGET_DIR")
                .output()
                .unwrap()
        };
        let output = run_script(false);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let commands = fs::read_to_string(&log).unwrap();
        assert!(commands.contains("cargo build --release --target riscv32imac-unknown-none-elf --bin quirky"));
        assert!(commands.contains("picotool uf2 convert target/riscv32imac-unknown-none-elf/release/quirky -t elf quirky.uf2 --family rp2350-riscv"));
        assert!(commands.contains("picotool load quirky.uf2 -x"));

        fs::remove_file(&log).unwrap();
        assert!(!run_script(true).status.success());
        assert!(!fs::read_to_string(&log).unwrap().contains("picotool"));
    }

    for example in ["ssd1306", "ld2410c", "quirky-pio"] {
        let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
            .current_dir(&dir)
            .args(["new", "unsupported", "--chip", "pico2", "--example", example])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("pico2 supports only the quirky, sha256, trng, rng, hmac-sha256, crypto, otp-crypto, low-power-idle, multicore-low-power, deep-sleep, deep-sleep-alarm, deep-sleep-resume, pio-uart and rtos-hasard-smoke examples"));
        assert!(!dir.join("unsupported").exists());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bk7238_quirky_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bk7238-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bk7238", "--chip", "bk7238", "--example", "quirky"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("bk7238 / quirky"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("./flash.sh build"));

    let root = dir.join("my-bk7238");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-bk7238\""));
    assert!(manifest.contains("hasard-bk7238-hal = { version = \"0.4.0\""));
    assert!(manifest.contains("strip = false"));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("assets/quirky.png"));
    assert!(main_rs.contains("wdt_feed"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(
        fs::read_to_string(root.join("README.md"))
            .unwrap()
            .contains("backup-full.bin")
    );
    assert!(
        fs::read_to_string(root.join(".cargo/config.toml"))
            .unwrap()
            .contains("thumbv5te-none-eabi")
    );
    assert!(root.join("build.rs").is_file());
    assert!(
        fs::read_to_string(root.join("bk7238.x"))
            .unwrap()
            .contains("0x00010000")
    );
    assert!(
        fs::read(root.join("assets/quirky.png"))
            .unwrap()
            .starts_with(b"\x89PNG\r\n\x1a\n")
    );
    assert!(
        Command::new("bash")
            .arg("-n")
            .arg(root.join("flash.sh"))
            .status()
            .unwrap()
            .success()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
        let bin = dir.join("bin");
        fs::create_dir(&bin).unwrap();
        for (name, contents) in [
            (
                "cargo",
                "#!/bin/sh\nprintf 'cargo strip=%s %s\\n' \"${CARGO_PROFILE_RELEASE_STRIP:-unset}\" \"$*\" >> \"$LOG\"\n[ \"${FAIL_BUILD:-0}\" = 0 ] || exit 1\nmkdir -p target/thumbv5te-none-eabi/release\nprintf elf > target/thumbv5te-none-eabi/release/my-bk7238\n",
            ),
            (
                "ltchiptool",
                "#!/bin/sh\nprintf 'ltchiptool %s\\n' \"$*\" >> \"$LOG\"\nif [ \"$1\" = elf2bin ]; then printf rbl > target/thumbv5te-none-eabi/release/image_bk7238_app.0x011000.rbl; fi\n",
            ),
            ("arm-none-eabi-gcc-nm", "#!/bin/sh\nexit 0\n"),
            ("arm-none-eabi-objcopy", "#!/bin/sh\nexit 0\n"),
        ] {
            let path = bin.join(name);
            fs::write(&path, contents).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let log = dir.join("commands.log");
        let run_script = |args: &[&str], port: &str, fail_build: bool| {
            Command::new(&script)
                .current_dir(&dir)
                .args(args)
                .env("HOME", &dir)
                .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
                .env("LOG", &log)
                .env("PORT", port)
                .env("FAIL_BUILD", if fail_build { "1" } else { "0" })
                .env_remove("CARGO_TARGET_DIR")
                .env_remove("LTCHIPTOOL")
                .output()
                .unwrap()
        };

        let output = run_script(&["build"], "/dev/fake", false);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let commands = fs::read_to_string(&log).unwrap();
        assert!(commands.contains(
            "cargo strip=none +nightly build -Z build-std=core --target thumbv5te-none-eabi --release --bin my-bk7238"
        ));
        assert!(commands.contains("ltchiptool elf2bin xh-wb3s target/thumbv5te-none-eabi/release/my-bk7238 0"));
        assert!(!commands.contains("flash write"));
        assert_eq!(fs::read(root.join("image_bk7238_app.0x011000.rbl")).unwrap(), b"rbl");

        fs::remove_file(&log).unwrap();
        let output = run_script(&[], "/dev/fake", false);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let commands = fs::read_to_string(&log).unwrap();
        assert!(commands.contains(&format!(
            "ltchiptool flash write -d /dev/fake -f bk7238 -s 0x11000 {}",
            root.join("image_bk7238_app.0x011000.rbl").display()
        )));

        fs::remove_file(&log).unwrap();
        let output = run_script(&[], "/dev/fake", true);
        assert!(!output.status.success());
        assert!(!fs::read_to_string(&log).unwrap().contains("ltchiptool"));
    }

    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "unsupported", "--chip", "bk7238", "--example", "ssd1306"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("bk7238 supports only the quirky, irq-tick, async-tick, pwm-oled and async-noatomic examples"));
    assert!(!dir.join("unsupported").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bk7238_irq_tick_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bk7238-irq-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bk7238-irq", "--chip", "bk7238", "--example", "irq-tick"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("bk7238 / irq-tick"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("./flash.sh build"));

    let root = dir.join("my-bk7238-irq");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("name = \"my-bk7238-irq\""));
    assert!(manifest.contains("hasard-bk7238-hal = { version = \"0.4.0\""));
    assert!(manifest.contains("critical-section-impl"));
    assert!(manifest.contains("time-driver"));
    assert!(manifest.contains("strip = false"));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("timer::start_periodic"));
    assert!(main_rs.contains("Channel::Timer1"));
    assert!(main_rs.contains("unmask_irq"));
    assert!(main_rs.contains("TIMER_CLOCK_HZ"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("wdt_feed"));
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("irq-tick"));
    assert!(readme.contains("0x0040_0000"));
    assert!(root.join("build.rs").is_file());
    assert!(
        fs::read_to_string(root.join(".cargo/config.toml"))
            .unwrap()
            .contains("thumbv5te-none-eabi")
    );
    assert!(
        fs::read_to_string(root.join("bk7238.x"))
            .unwrap()
            .contains("0x00010000")
    );
    assert!(
        Command::new("bash")
            .arg("-n")
            .arg(root.join("flash.sh"))
            .status()
            .unwrap()
            .success()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = root.join("flash.sh");
        assert_ne!(fs::metadata(&script).unwrap().permissions().mode() & 0o111, 0);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn generates_bk7238_async_tick_project() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("hasard-cli-bk7238-async-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hasard-cli"))
        .current_dir(&dir)
        .args(["new", "my-bk7238-async", "--chip", "bk7238", "--example", "async-tick"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("bk7238 / async-tick"));

    let root = dir.join("my-bk7238-async");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("hasard-bk7238-hal = { version = \"0.4.0\""));
    let main_rs = fs::read_to_string(root.join("src/main.rs")).unwrap();
    assert!(main_rs.contains("Timer::after_millis"));
    assert!(main_rs.contains("timer::start_periodic"));
    assert!(main_rs.contains("Ssd1306"));
    assert!(main_rs.contains("BK7238 ASYNC"));
    fs::remove_dir_all(dir).unwrap();
}
