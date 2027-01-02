use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    version,
    about,
    after_help = "Examples:\n  hasard-cli help new\n  hasard-cli new my-project --chip pico2 --example quirky\n  hasard-cli new my-project --chip pico2-w --example quirky\n      hasard-cli new my-project --chip pico2-w --example quirky-pio\n  hasard-cli new my-project --chip bl616 --example quirky\n  hasard-cli new my-project --chip bl616 --example ld2410c\n  hasard-cli new my-project --chip bl616 --example servo\n  hasard-cli new my-project --chip bl616 --example wifi-sdk-rust\n  hasard-cli new my-project --chip gd32vw553 --example quirky\n  hasard-cli new my-project --chip bk7238 --example quirky\n  hasard-cli new my-project --chip bk7238 --example irq-tick\n  hasard-cli new my-project --chip bk7238 --example async-tick\n  hasard-cli new my-project --chip bk7238 --example pwm-oled
  hasard-cli new my-project --chip bk7238 --example async-noatomic\n  hasard-cli new my-project --chip esp32-c3 --example adc1\n  hasard-cli new my-project --chip esp32-c3 --example pwm-led-fade\n  hasard-cli new my-project --chip esp32-c3 --example gpio-irq-button\n  hasard-cli new my-project --chip esp32-c3 --example temp-sensor\n  hasard-cli new my-project --chip esp32-c3 --example rng\n  hasard-cli new my-project --chip esp32-c3 --example timer\n  hasard-cli new my-project --chip esp32-c3 --example sha256\n  hasard-cli new my-project --chip gd32vw553 --example quirky-async\n  hasard-cli new my-project --chip ch32v203c8t6 --example ssd1306\n  hasard-cli new my-project --chip ch32v203c8t6 --example aht10\n  hasard-cli new my-project --chip ch32v203c8t6 --example lm75a\n  hasard-cli new my-project --chip ch32v203c8t6 --example apds9960\n  hasard-cli new my-project --chip ch32v203c8t6 --example apds9930\n  hasard-cli new my-project --chip ch32v203c8t6 --example vl53l0x\n  hasard-cli new my-project --chip ch32v203c8t6 --example ld2410c\n  hasard-cli new my-project --chip ch32v203c8t6 --example uart-irq-ld2410c\n  hasard-cli new my-project --chip ch32v203c8t6 --example uart-dma-tx\n  hasard-cli new my-project --chip ch32v203c8t6 --example uart-dma-rx\n  hasard-cli new my-project --chip ch32v203c8t6 --example uart-dma-irq\n  hasard-cli new my-project --chip ch32v203c8t6 --example iwdg-reset\n  hasard-cli new my-project --chip ch32v203c8t6 --example crc-test\n  hasard-cli new my-project --chip ch32v203c8t6 --example tim2-capture\n  hasard-cli new my-project --chip ch32v203c8t6 --example gpio-irq-button\n  hasard-cli new my-project --chip ch32v203c8t6 --example adc1-pot\n  hasard-cli new my-project --chip ch32v203c8t6 --example spi1-loopback\n  hasard-cli new my-project --chip ch32v203c8t6 --example gc9a01-quirky\n  hasard-cli quirky"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Generate a new embedded project.
    #[command(
        after_help = "Supported combinations:\n  esp32-c3:       ld2410c, ssd1306, quirky, gc9a01, adc1, pwm-led-fade, gpio-irq-button, temp-sensor, rng, timer, sha256, rtos-hasard-smoke\n  bl616:          quirky, ld2410c, gc9a01, boot-button, servo, flame-ssd1306, wdg-dma-ssd1306, trng, sha256, aes128, crypto, ssd1306-counter, rtos-ssd1306-counter, rtos-hasard-smoke, wifi-sdk-rust (WiFi/RTOS require Bouffalo Lab SDK)\n  pico2:          quirky, sha256, trng, rng, hmac-sha256, crypto, otp-crypto, low-power-idle, multicore-low-power, deep-sleep, deep-sleep-alarm, deep-sleep-resume, rtos-hasard-smoke\n  pico2-w:        quirky, quirky-pio\n  bk7238:         quirky, irq-tick, async-tick, pwm-oled, async-noatomic\n  ch32v203c8t6:   ssd1306, aht10, lm75a, apds9960, apds9930, vl53l0x, ld2410c, uart-irq-ld2410c, uart-dma-tx, uart-dma-rx, uart-dma-irq, iwdg-reset, crc-test, tim2-capture, gpio-irq-button, adc1-pot, adc1-dma, spi1-loopback, pwm-led-fade, dma-mem2mem, spi1-dma-tx, spi1-dma-irq, spi1-dma-loopback, gc9a01-quirky\n  gd32vw553:      quirky, quirky-async, st7789v, iwdg-reset, pwm-led-fade, adc-temp, gpio-irq-button, uart-dma-rx, uart-dma-tx, uart-dma-async, rtos-hasard-smoke"
    )]
    New(NewArgs),
    /// Display Quirky, the Hasard mascot.
    Quirky,
}

#[derive(Debug, Args)]
struct NewArgs {
    /// Name of the new project directory and Cargo package.
    project_name: String,
    /// Target chip.
    #[arg(long, value_enum)]
    chip: Chip,
    /// Starter application to generate.
    #[arg(long, value_enum)]
    example: Example,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Chip {
    #[value(name = "ch32v203c8t6")]
    Ch32v203c8t6,
    #[value(name = "esp32-c3")]
    Esp32C3,
    #[value(name = "bl616", alias = "bl61x")]
    Bl616,
    #[value(name = "gd32vw553", alias = "gd32vw55x")]
    Gd32vw553,
    #[value(name = "pico2")]
    Pico2,
    #[value(name = "pico2-w")]
    Pico2W,
    #[value(name = "bk7238")]
    Bk7238,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum Example {
    #[value(name = "ld2410c")]
    Ld2410c,
    #[value(name = "uart-irq-ld2410c")]
    UartIrqLd2410c,
    #[value(name = "uart-dma-tx")]
    UartDmaTx,
    #[value(name = "uart-dma-rx")]
    UartDmaRx,
    #[value(name = "uart-dma-async")]
    UartDmaAsync,
    #[value(name = "tim-capture")]
    TimCapture,
    #[value(name = "trng")]
    Trng,
    #[value(name = "uart-dma-irq")]
    UartDmaIrq,
    #[value(name = "iwdg-reset")]
    IwdgReset,
    #[value(name = "crc-test")]
    CrcTest,
    #[value(name = "tim2-capture")]
    Tim2Capture,
    #[value(name = "gpio-irq-button")]
    GpioIrqButton,
    #[value(name = "irq-tick")]
    IrqTick,
    #[value(name = "async-tick")]
    AsyncTick,
    #[value(name = "pwm-oled")]
    PwmOled,
    #[value(name = "async-noatomic")]
    AsyncNoatomic,
    #[value(name = "adc1-pot")]
    Adc1Pot,
    #[value(name = "adc1")]
    Adc1,
    #[value(name = "temp-sensor")]
    TempSensor,
    #[value(name = "rng")]
    Rng,
    #[value(name = "timer")]
    Timer,
    #[value(name = "sha256")]
    Sha256,
    #[value(name = "hmac-sha256")]
    HmacSha256,
    #[value(name = "aes128")]
    Aes128,
    #[value(name = "crypto")]
    Crypto,
    #[value(name = "otp-crypto")]
    OtpCrypto,
    #[value(name = "low-power-idle")]
    LowPowerIdle,
    #[value(name = "multicore-low-power")]
    MulticoreLowPower,
    #[value(name = "deep-sleep")]
    DeepSleep,
    #[value(name = "deep-sleep-alarm")]
    DeepSleepAlarm,
    #[value(name = "deep-sleep-resume")]
    DeepSleepResume,
    #[value(name = "pio-uart")]
    PioUart,
    #[value(name = "adc1-dma")]
    Adc1Dma,
    #[value(name = "spi1-loopback")]
    Spi1Loopback,
    #[value(name = "pwm-led-fade")]
    PwmLedFade,
    #[value(name = "dma-mem2mem")]
    DmaMem2mem,
    #[value(name = "spi1-dma-tx")]
    Spi1DmaTx,
    #[value(name = "spi1-dma-irq")]
    Spi1DmaIrq,
    #[value(name = "spi1-dma-loopback")]
    Spi1DmaLoopback,
    #[value(name = "ssd1306")]
    Ssd1306,
    #[value(name = "i2c-irq-ssd1306")]
    I2cIrqSsd1306,
    #[value(name = "aht10")]
    Aht10,
    #[value(name = "lm75a")]
    Lm75a,
    #[value(name = "apds9960")]
    Apds9960,
    #[value(name = "apds9930")]
    Apds9930,
    #[value(name = "vl53l0x")]
    Vl53l0x,
    #[value(name = "gc9a01")]
    Gc9a01,
    #[value(name = "gc9a01-quirky")]
    Gc9a01Quirky,
    #[value(name = "boot-button")]
    BootButton,
    #[value(name = "servo")]
    Servo,
    #[value(name = "flame-ssd1306")]
    FlameSsd1306,
    #[value(name = "wdg-dma-ssd1306")]
    WdgDmaSsd1306,
    #[value(name = "ssd1306-counter")]
    Ssd1306Counter,
    #[value(name = "rtos-ssd1306-counter")]
    RtosSsd1306Counter,
    #[value(name = "rtos-hasard-smoke")]
    RtosHasardSmoke,
    /// Native RTOS + hasard-sync Signal + TRNG/SHA256 crypto smoke (no SDK/FreeRTOS)
    #[value(name = "rtos-sync-crypto")]
    RtosSyncCrypto,
    /// Native RTOS + async hasard-time Timer smoke (no SDK/FreeRTOS)
    #[value(name = "rtos-async-timer")]
    RtosAsyncTimer,
    /// Native RTOS + hasard-executor async smoke (no SDK/FreeRTOS)
    #[value(name = "rtos-executor")]
    RtosExecutor,
    #[value(name = "wifi-sdk-rust")]
    WifiSdkRust,
    #[value(name = "quirky")]
    Quirky,
    #[value(name = "quirky-async")]
    QuirkyAsync,
    #[value(name = "adc-temp")]
    AdcTemp,
    #[value(name = "st7789v")]
    St7789v,
    #[value(name = "quirky-pio")]
    QuirkyPio,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match cli.command {
        Command::New(args) => generate_project(args),
        Command::Quirky => {
            println!("{QUIRKY_ART}\n\nThanks to use the hasard async ecosystem!!");
            Ok(())
        }
    }
}

const QUIRKY_ART: &str = r#"
                                    ░▒▒░
                            ░     ░▒▒▒▒▒
       ░▒▒▒▒▒░░     ░░░░░▒░░▒▒▒▒░░░▒▒▒▓▓░
      ░▒▒▒▒▒▒▒▒▒▒░░░░░░  ░▒░░ ░░▒░░▒▒▒▓▓▒
      ▒▓▓▓▓▒▒░░▒▒▒░░░░░░░░░░░░  ░░░▒▒░▓▓▒
      ▒▓▓▓▓▒▒░░░░░▒░░░░░░░ ░░▒▒▒░░░░ ░▒▓░
      ░▒▓▓▓▓▒░░ ░░░░    ░▒▒▒▒▒▒▒▒▓▒▓▒▒▒░
        ▒▒▒▓▓▒▒░░░ ░░▒▒░░▒▓▒▒▒▒▒▒▒▒▓▓ ░░
           ░░░ ░░ ▒▓▒░   ░░▓▓▒▒▒▒▒▒▒▓░ ░░
          ░▒░ ░░ ░▓▓▒░     ░▓▓▒▒▒▒▒▒▒▒░░▒▓░
         ░▒░░░░ ░▓█▓▒▒   ░░▒▓▓█▓▓▓░▒▒▒▓█▓██░
         ░▒░   ░▒▓▓▓▒▒▒▓▓██▒▒▓▓▓▓▓▓▒░▒▓▓▒▓█░
     ░░░░░░░░  ░▒▓▓▓▒▓▓▓▓▓▓▓▒░░░░░   ░▓▓▓▓▒
       ░ ░░░   ░░░▒▒▒▓▓▓▓▓▓▓▓▓▒░▒▒▒▒░▓▓▓▒░
       ░░░░   ░▒▒░  ░░░░░░░▒▒▒▓▓▓▒▒▒▒▒░
    ░▒▒▒▒░░   ░░░▓░            ░░░▒░   ░░
    ░░░   ░  ░░░░▒▒░░░     ░░░  ░░░░░░░░░
  ░░░░░  ░░░▒▒░░░░▒▒▓▒░ ░░░  ░░░   ░░░░░░░░
 ░░░░    ▒▒▒░░░░░░░▒▒▒▒▒ ░░░░  ░░░░ ░▒▒░░░▒
░░    ░░▓▒▒░░░░░░░░▒▒▓▒░░ ░░░░  ░░▒▓▒░▒▒░░░░
 ░░░░░ ▒▓▒▒░░░░░ ░░▒▒▒▒░   ░░░░░░ ░▒░░▒▒░░░░▒░
 ░░░░  ▒▓▒▒▒░░░░░░░░▒░░        ░▒░ ░░░░░░░ ░▒▓░
       ░▒▒▒▒░░░░░              ░░░░  ░░░░  ░░▒▒
    ░░   ░░░░░░              ░░░░ ░     ░ ░░░▒▓▒"#;

fn generate_project(args: NewArgs) -> Result<(), Box<dyn Error>> {
    validate_project_name(&args.project_name)?;

    if matches!((args.chip, args.example), (Chip::Bl616, Example::WifiSdkRust)) {
        let root = Path::new(&args.project_name);
        fs::create_dir(root)?;
        let files: [(&str, &str); 8] = [
            (
                "Cargo.toml",
                include_str!("../templates/bl616/wifi-sdk-rust/Cargo.toml.template"),
            ),
            ("README.md", include_str!("../templates/bl616/wifi-sdk-rust/README.md")),
            (
                ".cargo/config.toml",
                include_str!("../templates/bl616/wifi-sdk-rust/.cargo/config.toml"),
            ),
            (
                ".gitignore",
                include_str!("../templates/bl616/wifi-sdk-rust/.gitignore"),
            ),
            ("build.sh", include_str!("../templates/bl616/wifi-sdk-rust/build.sh")),
            ("c_main.c", include_str!("../templates/bl616/wifi-sdk-rust/c_main.c")),
            (
                "src/lib.rs",
                include_str!("../templates/bl616/wifi-sdk-rust/src/lib.rs"),
            ),
            (
                "src/app.rs",
                include_str!("../templates/bl616/wifi-sdk-rust/src/app.rs"),
            ),
        ];
        for (relative_path, contents) in files {
            let destination = root.join(relative_path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            let contents = contents
                .replace("{{project-name}}", &args.project_name)
                .replace("{{project_name}}", &args.project_name)
                .replace("{{board_name}}", "bl616");
            fs::write(destination, contents)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let script = root.join("build.sh");
            if script.exists() {
                fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
            }
        }
        println!(
            "Created Hasard project '{}' for bl616 (wifi-sdk-rust).",
            args.project_name
        );
        println!();
        println!("Next steps:");
        println!("  cd {}", args.project_name);
        println!("  export BL_SDK_BASE=/path/to/bouffalo_sdk");
        println!("  export WIFI_SSID=... WIFI_PASS=...");
        println!("  ./build.sh            # build");
        println!("  COMX=/dev/ttyUSB0 ./build.sh flash");
        return Ok(());
    }

    let (board_name, example_name, files): (&str, &str, Vec<(&str, &str)>) = match (args.chip, args.example) {
        (Chip::Ch32v203c8t6, Example::Aht10) => (
            "ch32v203c8t6",
            "aht10",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/aht10/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/ch32v203c8t6/aht10/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/aht10/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/aht10/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::Lm75a) => (
            "ch32v203c8t6",
            "lm75a",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/lm75a/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/ch32v203c8t6/lm75a/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/lm75a/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/lm75a/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::Apds9960) => (
            "ch32v203c8t6",
            "apds9960",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/apds9960/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/apds9960/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/apds9960/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/apds9960/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::Apds9930) => (
            "ch32v203c8t6",
            "apds9930",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/apds9930/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/apds9930/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/apds9930/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/apds9930/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::Vl53l0x) => (
            "ch32v203c8t6",
            "vl53l0x",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/vl53l0x/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/ch32v203c8t6/vl53l0x/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/vl53l0x/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/vl53l0x/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::Ld2410c) => (
            "ch32v203c8t6",
            "ld2410c",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/ld2410c/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/ch32v203c8t6/ld2410c/README.md")),
                ("build.rs", include_str!("../templates/ch32v203c8t6/ld2410c/build.rs")),
                ("memory.x", include_str!("../templates/ch32v203c8t6/ld2410c/memory.x")),
                ("flash.sh", include_str!("../templates/ch32v203c8t6/ld2410c/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/ld2410c/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/ld2410c/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::UartIrqLd2410c) => (
            "ch32v203c8t6",
            "uart-irq-ld2410c",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::UartDmaTx) => (
            "ch32v203c8t6",
            "uart-dma-tx",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/uart-dma-tx/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::UartDmaRx) => (
            "ch32v203c8t6",
            "uart-dma-rx",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/uart-dma-rx/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::UartDmaRx) => (
            "gd32vw553",
            "uart-dma-rx",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/uart-dma-rx/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/uart-dma-rx/README.md"),
                ),
                ("build.rs", include_str!("../templates/gd32vw553/uart-dma-rx/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/uart-dma-rx/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/uart-dma-rx/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/uart-dma-rx/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/uart-dma-rx/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::UartDmaAsync) => (
            "gd32vw553",
            "uart-dma-async",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/uart-dma-async/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/uart-dma-async/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/gd32vw553/uart-dma-async/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/gd32vw553/uart-dma-async/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/gd32vw553/uart-dma-async/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/uart-dma-async/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/uart-dma-async/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::TimCapture) => (
            "gd32vw553",
            "tim-capture",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/tim-capture/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/tim-capture/README.md"),
                ),
                ("build.rs", include_str!("../templates/gd32vw553/tim-capture/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/tim-capture/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/tim-capture/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/tim-capture/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/tim-capture/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::Trng) => (
            "gd32vw553",
            "trng",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/trng/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/gd32vw553/trng/README.md")),
                ("build.rs", include_str!("../templates/gd32vw553/trng/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/trng/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/trng/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/trng/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/gd32vw553/trng/src/main.rs")),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::UartDmaIrq) => (
            "ch32v203c8t6",
            "uart-dma-irq",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/uart-dma-irq/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::IwdgReset) => (
            "ch32v203c8t6",
            "iwdg-reset",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/iwdg-reset/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::CrcTest) => (
            "ch32v203c8t6",
            "crc-test",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/crc-test/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/crc-test/README.md"),
                ),
                ("build.rs", include_str!("../templates/ch32v203c8t6/crc-test/build.rs")),
                ("memory.x", include_str!("../templates/ch32v203c8t6/crc-test/memory.x")),
                ("flash.sh", include_str!("../templates/ch32v203c8t6/crc-test/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/crc-test/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/crc-test/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::Tim2Capture) => (
            "ch32v203c8t6",
            "tim2-capture",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/tim2-capture/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::GpioIrqButton) => (
            "ch32v203c8t6",
            "gpio-irq-button",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/gpio-irq-button/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Spi1Loopback) => (
            "ch32v203c8t6",
            "spi1-loopback",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-loopback/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Adc1Pot) => (
            "ch32v203c8t6",
            "adc1-pot",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/adc1-pot/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/adc1-pot/README.md"),
                ),
                ("build.rs", include_str!("../templates/ch32v203c8t6/adc1-pot/build.rs")),
                ("memory.x", include_str!("../templates/ch32v203c8t6/adc1-pot/memory.x")),
                ("flash.sh", include_str!("../templates/ch32v203c8t6/adc1-pot/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/adc1-pot/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/adc1-pot/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Adc1Dma) => (
            "ch32v203c8t6",
            "adc1-dma",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/adc1-dma/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/adc1-dma/README.md"),
                ),
                ("build.rs", include_str!("../templates/ch32v203c8t6/adc1-dma/build.rs")),
                ("memory.x", include_str!("../templates/ch32v203c8t6/adc1-dma/memory.x")),
                ("flash.sh", include_str!("../templates/ch32v203c8t6/adc1-dma/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/adc1-dma/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/adc1-dma/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::PwmLedFade) => (
            "ch32v203c8t6",
            "pwm-led-fade",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/pwm-led-fade/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::DmaMem2mem) => (
            "ch32v203c8t6",
            "dma-mem2mem",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/dma-mem2mem/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Spi1DmaTx) => (
            "ch32v203c8t6",
            "spi1-dma-tx",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-tx/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Spi1DmaIrq) => (
            "ch32v203c8t6",
            "spi1-dma-irq",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-irq/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Spi1DmaLoopback) => (
            "ch32v203c8t6",
            "spi1-dma-loopback",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/spi1-dma-loopback/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Gc9a01Quirky) => (
            "ch32v203c8t6",
            "gc9a01-quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/gc9a01-quirky/src/main.rs"),
                ),
            ],
        ),

        (Chip::Ch32v203c8t6, Example::Ssd1306) => (
            "ch32v203c8t6",
            "ssd1306",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/ssd1306/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/ch32v203c8t6/ssd1306/README.md")),
                ("build.rs", include_str!("../templates/ch32v203c8t6/ssd1306/build.rs")),
                ("memory.x", include_str!("../templates/ch32v203c8t6/ssd1306/memory.x")),
                ("flash.sh", include_str!("../templates/ch32v203c8t6/ssd1306/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/ssd1306/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/ssd1306/src/main.rs"),
                ),
            ],
        ),
        (Chip::Ch32v203c8t6, Example::I2cIrqSsd1306) => (
            "ch32v203c8t6",
            "i2c-irq-ssd1306",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/src/main.rs"),
                ),
            ],
        ),
        (Chip::Esp32C3, Example::Ld2410c) => (
            "esp32-c3",
            "ld2410c",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/ld2410c/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/ld2410c/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/ld2410c/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/ld2410c/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::Ssd1306) => (
            "esp32-c3",
            "ssd1306",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/ssd1306/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/ssd1306/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/ssd1306/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/ssd1306/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::Gc9a01) => (
            "esp32-c3",
            "gc9a01",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/gc9a01/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/gc9a01/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/gc9a01/cargo-config.toml"),
                ),
                (
                    "src/gc9a01.rs",
                    include_str!("../templates/esp32-c3/gc9a01/src/gc9a01.rs"),
                ),
            ],
        ),
        (Chip::Esp32C3, Example::Quirky) => (
            "esp32-c3",
            "quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/quirky/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/quirky/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/ssd1306/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/quirky/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::Adc1) => (
            "esp32-c3",
            "adc1",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/adc1/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/adc1/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/adc1/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/adc1/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::PwmLedFade) => (
            "esp32-c3",
            "pwm_led",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/pwm-led/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/pwm-led/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/pwm-led/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/pwm-led/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::GpioIrqButton) => (
            "esp32-c3",
            "gpio_irq_button",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/gpio-irq-button/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/esp32-c3/gpio-irq-button/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/gpio-irq-button/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/esp32-c3/gpio-irq-button/src/main.rs"),
                ),
            ],
        ),
        (Chip::Esp32C3, Example::TempSensor) => (
            "esp32-c3",
            "temp_sensor",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/temp-sensor/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/temp-sensor/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/temp-sensor/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/esp32-c3/temp-sensor/src/main.rs"),
                ),
            ],
        ),
        (Chip::Esp32C3, Example::Rng) => (
            "esp32-c3",
            "rng",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/rng/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/rng/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/rng/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/rng/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::Timer) => (
            "esp32-c3",
            "timer",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/timer/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/timer/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/timer/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/timer/src/main.rs")),
            ],
        ),
        (Chip::Esp32C3, Example::Sha256) => (
            "esp32-c3",
            "sha256",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/sha256/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/esp32-c3/sha256/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/sha256/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/esp32-c3/sha256/src/main.rs")),
            ],
        ),
        (Chip::Bl616, Example::Quirky) => (
            "bl616",
            "quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/quirky/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/quirky/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bl616/quirky/src/main.rs")),
            ],
        ),
        (Chip::Bk7238, Example::Quirky) => (
            "bk7238",
            "quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bk7238/quirky/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bk7238/quirky/README.md")),
                ("build.rs", include_str!("../templates/bk7238/quirky/build.rs")),
                ("bk7238.x", include_str!("../templates/bk7238/quirky/bk7238.x")),
                ("flash.sh", include_str!("../templates/bk7238/quirky/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bk7238/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bk7238/quirky/src/main.rs")),
            ],
        ),
        (Chip::Bk7238, Example::IrqTick) => (
            "bk7238",
            "irq-tick",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bk7238/irq-tick/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bk7238/irq-tick/README.md")),
                ("build.rs", include_str!("../templates/bk7238/irq-tick/build.rs")),
                ("bk7238.x", include_str!("../templates/bk7238/irq-tick/bk7238.x")),
                ("flash.sh", include_str!("../templates/bk7238/irq-tick/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bk7238/irq-tick/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bk7238/irq-tick/src/main.rs")),
            ],
        ),
        (Chip::Bk7238, Example::AsyncTick) => (
            "bk7238",
            "async-tick",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bk7238/async-tick/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bk7238/async-tick/README.md")),
                ("build.rs", include_str!("../templates/bk7238/async-tick/build.rs")),
                ("bk7238.x", include_str!("../templates/bk7238/async-tick/bk7238.x")),
                ("flash.sh", include_str!("../templates/bk7238/async-tick/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bk7238/async-tick/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bk7238/async-tick/src/main.rs")),
            ],
        ),
        (Chip::Bk7238, Example::PwmOled) => (
            "bk7238",
            "pwm-oled",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bk7238/pwm-oled/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bk7238/pwm-oled/README.md")),
                ("build.rs", include_str!("../templates/bk7238/pwm-oled/build.rs")),
                ("bk7238.x", include_str!("../templates/bk7238/pwm-oled/bk7238.x")),
                ("flash.sh", include_str!("../templates/bk7238/pwm-oled/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bk7238/pwm-oled/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bk7238/pwm-oled/src/main.rs")),
            ],
        ),
        (Chip::Bk7238, Example::AsyncNoatomic) => (
            "bk7238",
            "async-noatomic",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bk7238/async-noatomic/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bk7238/async-noatomic/README.md")),
                ("build.rs", include_str!("../templates/bk7238/async-noatomic/build.rs")),
                ("bk7238.x", include_str!("../templates/bk7238/async-noatomic/bk7238.x")),
                ("flash.sh", include_str!("../templates/bk7238/async-noatomic/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bk7238/async-noatomic/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bk7238/async-noatomic/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::Quirky) => (
            "gd32vw553",
            "quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/quirky/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/gd32vw553/quirky/README.md")),
                ("build.rs", include_str!("../templates/gd32vw553/quirky/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/quirky/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/quirky/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/gd32vw553/quirky/src/main.rs")),
            ],
        ),
        (Chip::Gd32vw553, Example::QuirkyAsync) => (
            "gd32vw553",
            "quirky-async",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/quirky-async/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/quirky-async/README.md"),
                ),
                ("build.rs", include_str!("../templates/gd32vw553/quirky-async/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/quirky-async/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/quirky-async/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/quirky-async/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/quirky-async/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::St7789v) => (
            "gd32vw553",
            "st7789v",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/st7789v/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/gd32vw553/st7789v/README.md")),
                ("build.rs", include_str!("../templates/gd32vw553/st7789v/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/st7789v/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/st7789v/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/st7789v/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/st7789v/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::IwdgReset) => (
            "gd32vw553",
            "iwdg-reset",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/iwdg-reset/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/gd32vw553/iwdg-reset/README.md")),
                ("build.rs", include_str!("../templates/gd32vw553/iwdg-reset/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/iwdg-reset/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/iwdg-reset/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/iwdg-reset/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/iwdg-reset/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::PwmLedFade) => (
            "gd32vw553",
            "pwm-led-fade",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/pwm-led-fade/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/pwm-led-fade/README.md"),
                ),
                ("build.rs", include_str!("../templates/gd32vw553/pwm-led-fade/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/pwm-led-fade/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/pwm-led-fade/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/pwm-led-fade/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/pwm-led-fade/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::AdcTemp) => (
            "gd32vw553",
            "adc-temp",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/adc-temp/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/gd32vw553/adc-temp/README.md")),
                ("build.rs", include_str!("../templates/gd32vw553/adc-temp/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/adc-temp/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/adc-temp/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/adc-temp/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/adc-temp/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::GpioIrqButton) => (
            "gd32vw553",
            "gpio-irq-button",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/gpio-irq-button/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/gpio-irq-button/README.md"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/gd32vw553/gpio-irq-button/build.rs"),
                ),
                (
                    "memory.x",
                    include_str!("../templates/gd32vw553/gpio-irq-button/memory.x"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/gd32vw553/gpio-irq-button/flash.sh"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/gpio-irq-button/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/gpio-irq-button/src/main.rs"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::UartDmaTx) => (
            "gd32vw553",
            "uart-dma-tx",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/uart-dma-tx/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/uart-dma-tx/README.md"),
                ),
                ("build.rs", include_str!("../templates/gd32vw553/uart-dma-tx/build.rs")),
                ("memory.x", include_str!("../templates/gd32vw553/uart-dma-tx/memory.x")),
                ("flash.sh", include_str!("../templates/gd32vw553/uart-dma-tx/flash.sh")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/uart-dma-tx/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/uart-dma-tx/src/main.rs"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Ld2410c) => (
            "bl616",
            "ld2410c",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/ld2410c/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/ld2410c/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bl616/ld2410c/src/main.rs")),
            ],
        ),
        (Chip::Bl616, Example::Gc9a01) => (
            "bl616",
            "gc9a01",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/gc9a01/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/gc9a01/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/bl616/gc9a01/src/main.rs")),
            ],
        ),
        (Chip::Bl616, Example::BootButton) => (
            "bl616",
            "boot-button",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/boot-button/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/boot-button/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/quirky/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/boot-button/src/main.rs"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Servo) => (
            "bl616",
            "servo",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/servo/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/servo/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/servo/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/servo/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::FlameSsd1306) => (
            "bl616",
            "flame-ssd1306",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/flame-ssd1306/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/flame-ssd1306/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/flame-ssd1306/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/flame-ssd1306/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::WdgDmaSsd1306) => (
            "bl616",
            "wdg-dma-ssd1306",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/wdg-dma-ssd1306/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/bl616/wdg-dma-ssd1306/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/wdg-dma-ssd1306/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/wdg-dma-ssd1306/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Trng) => (
            "bl616",
            "trng",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/trng/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/trng/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/trng/cargo-config.toml"),
                ),
                ("build.rs", include_str!("../templates/bl616/trng/build.rs")),
                ("memory.x", include_str!("../templates/bl616/trng/memory.x")),
                ("flash.sh", include_str!("../templates/bl616/trng/flash.sh")),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/trng/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Sha256) => (
            "bl616",
            "sha256",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/sha256/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/sha256/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/sha256/cargo-config.toml"),
                ),
                ("build.rs", include_str!("../templates/bl616/sha256/build.rs")),
                ("memory.x", include_str!("../templates/bl616/sha256/memory.x")),
                ("flash.sh", include_str!("../templates/bl616/sha256/flash.sh")),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/sha256/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Aes128) => (
            "bl616",
            "aes128",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/aes128/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/aes128/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/aes128/cargo-config.toml"),
                ),
                ("build.rs", include_str!("../templates/bl616/aes128/build.rs")),
                ("memory.x", include_str!("../templates/bl616/aes128/memory.x")),
                ("flash.sh", include_str!("../templates/bl616/aes128/flash.sh")),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/aes128/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Crypto) => (
            "bl616",
            "crypto",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/crypto/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/crypto/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/crypto/cargo-config.toml"),
                ),
                ("build.rs", include_str!("../templates/bl616/crypto/build.rs")),
                ("memory.x", include_str!("../templates/bl616/crypto/memory.x")),
                ("flash.sh", include_str!("../templates/bl616/crypto/flash.sh")),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/crypto/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::Ssd1306Counter) => (
            "bl616",
            "ssd1306-counter",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/ssd1306-counter/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/bl616/ssd1306-counter/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/ssd1306-counter/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/ssd1306-counter/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::RtosSsd1306Counter) => (
            "bl616",
            "rtos-ssd1306-counter",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/rtos-ssd1306-counter/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/bl616/rtos-ssd1306-counter/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/rtos-ssd1306-counter/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/rtos-ssd1306-counter/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::RtosHasardSmoke) => (
            "bl616",
            "rtos-hasard-smoke",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/rtos-hasard-smoke/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/bl616/rtos-hasard-smoke/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/rtos-hasard-smoke/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/rtos-hasard-smoke/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Esp32C3, Example::RtosHasardSmoke) => (
            "esp32-c3",
            "rtos-hasard-smoke",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/esp32-c3/rtos-hasard-smoke/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/esp32-c3/rtos-hasard-smoke/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/esp32-c3/rtos-hasard-smoke/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/esp32-c3/rtos-hasard-smoke/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Gd32vw553, Example::RtosHasardSmoke) => (
            "gd32vw553",
            "rtos-hasard-smoke",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/gd32vw553/rtos-hasard-smoke/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/gd32vw553/rtos-hasard-smoke/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/gd32vw553/rtos-hasard-smoke/.cargo/config.toml"),
                ),
                (
                    "build.rs",
                    include_str!("../templates/gd32vw553/rtos-hasard-smoke/build.rs"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/gd32vw553/rtos-hasard-smoke/flash.sh"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/gd32vw553/rtos-hasard-smoke/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::RtosSyncCrypto) => (
            "bl616",
            "rtos-sync-crypto",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/rtos-sync-crypto/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/bl616/rtos-sync-crypto/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/rtos-sync-crypto/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/rtos-sync-crypto/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::RtosAsyncTimer) => (
            "bl616",
            "rtos-async-timer",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/rtos-async-timer/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/bl616/rtos-async-timer/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/rtos-async-timer/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/rtos-async-timer/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Bl616, Example::RtosExecutor) => (
            "bl616",
            "rtos-executor",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/bl616/rtos-executor/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/bl616/rtos-executor/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/bl616/rtos-executor/.cargo/config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/bl616/rtos-executor/src/main.rs.template"),
                ),
            ],
        ),
        (Chip::Pico2W, Example::Quirky) => (
            "pico2-w",
            "quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2-w/quirky/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2-w/quirky/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2-w/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2-w/quirky/src/main.rs")),
            ],
        ),
        (Chip::Pico2, Example::Quirky) => (
            "pico2",
            "quirky",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/quirky/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/README.MD")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/quirky/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/quirky/src/main.rs")),
            ],
        ),
        (Chip::Pico2, Example::Sha256) => (
            "pico2",
            "sha256",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/sha256/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/sha256/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/sha256/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/sha256/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/sha256/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::Trng) => (
            "pico2",
            "trng",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/trng/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/trng/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/trng/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/trng/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/trng/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::Crypto) => (
            "pico2",
            "crypto",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/crypto/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/crypto/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/crypto/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/crypto/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/crypto/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::Rng) => (
            "pico2",
            "rng",
            vec![
                ("Cargo.toml", include_str!("../templates/pico2/rng/Cargo.toml.template")),
                ("README.md", include_str!("../templates/pico2/rng/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/rng/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/rng/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/rng/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::HmacSha256) => (
            "pico2",
            "hmac-sha256",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/hmac-sha256/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/hmac-sha256/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/hmac-sha256/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2/hmac-sha256/src/main.rs"),
                ),
                ("flash.sh", include_str!("../templates/pico2/hmac-sha256/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::OtpCrypto) => (
            "pico2",
            "otp-crypto",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/otp-crypto/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/otp-crypto/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/otp-crypto/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/otp-crypto/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/otp-crypto/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::LowPowerIdle) => (
            "pico2",
            "low-power-idle",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/low-power-idle/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/low-power-idle/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/low-power-idle/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2/low-power-idle/src/main.rs"),
                ),
                ("flash.sh", include_str!("../templates/pico2/low-power-idle/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::MulticoreLowPower) => (
            "pico2",
            "multicore-low-power",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/multicore-low-power/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/pico2/multicore-low-power/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/multicore-low-power/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2/multicore-low-power/src/main.rs"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/pico2/multicore-low-power/flash.sh"),
                ),
            ],
        ),
        (Chip::Pico2, Example::DeepSleep) => (
            "pico2",
            "deep-sleep",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/deep-sleep/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/deep-sleep/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/deep-sleep/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/deep-sleep/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/deep-sleep/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::DeepSleepAlarm) => (
            "pico2",
            "deep-sleep-alarm",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/deep-sleep-alarm/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/pico2/deep-sleep-alarm/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/deep-sleep-alarm/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2/deep-sleep-alarm/src/main.rs"),
                ),
                ("flash.sh", include_str!("../templates/pico2/deep-sleep-alarm/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::DeepSleepResume) => (
            "pico2",
            "deep-sleep-resume",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/deep-sleep-resume/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/pico2/deep-sleep-resume/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/deep-sleep-resume/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2/deep-sleep-resume/src/main.rs"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/pico2/deep-sleep-resume/flash.sh"),
                ),
            ],
        ),
        (Chip::Pico2, Example::PioUart) => (
            "pico2",
            "pio-uart",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/pio-uart/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2/pio-uart/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/pio-uart/cargo-config.toml"),
                ),
                ("src/main.rs", include_str!("../templates/pico2/pio-uart/src/main.rs")),
                ("flash.sh", include_str!("../templates/pico2/pio-uart/flash.sh")),
            ],
        ),
        (Chip::Pico2, Example::RtosHasardSmoke) => (
            "pico2",
            "rtos-hasard-smoke",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2/rtos-hasard-smoke/Cargo.toml.template"),
                ),
                (
                    "README.md",
                    include_str!("../templates/pico2/rtos-hasard-smoke/README.md"),
                ),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2/rtos-hasard-smoke/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2/rtos-hasard-smoke/src/main.rs.template"),
                ),
                (
                    "flash.sh",
                    include_str!("../templates/pico2/rtos-hasard-smoke/flash.sh"),
                ),
            ],
        ),
        (Chip::Pico2W, Example::QuirkyPio) => (
            "pico2-w",
            "quirky-pio",
            vec![
                (
                    "Cargo.toml",
                    include_str!("../templates/pico2-w/quirky-pio/Cargo.toml.template"),
                ),
                ("README.md", include_str!("../templates/pico2-w/quirky-pio/README.md")),
                (
                    ".cargo/config.toml",
                    include_str!("../templates/pico2-w/quirky/cargo-config.toml"),
                ),
                (
                    "src/main.rs",
                    include_str!("../templates/pico2-w/quirky-pio/src/main.rs"),
                ),
            ],
        ),
        (Chip::Esp32C3, Example::Aht10) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "aht10 is only available for ch32v203c8t6").into());
        }
        (Chip::Esp32C3, Example::Lm75a) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "lm75a is only available for ch32v203c8t6").into());
        }
        (Chip::Esp32C3, Example::Apds9960) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "apds9960 is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Apds9930) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "apds9930 is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Vl53l0x) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "vl53l0x is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::QuirkyPio) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "quirky-pio is only available for pico2-w").into());
        }
        (Chip::Esp32C3, Example::BootButton) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "boot-button is only available for bl616").into());
        }
        (Chip::Pico2, Example::BootButton) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "boot-button is only available for bl616").into());
        }
        (Chip::Pico2W, Example::BootButton) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "boot-button is only available for bl616").into());
        }
        (Chip::Ch32v203c8t6, Example::BootButton) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "boot-button is only available for bl616").into());
        }
        (Chip::Esp32C3, Example::I2cIrqSsd1306)
        | (Chip::Pico2, Example::I2cIrqSsd1306)
        | (Chip::Pico2W, Example::I2cIrqSsd1306)
        | (Chip::Bl616, Example::I2cIrqSsd1306) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "i2c-irq-ssd1306 is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::UartIrqLd2410c)
        | (Chip::Pico2, Example::UartIrqLd2410c)
        | (Chip::Pico2W, Example::UartIrqLd2410c)
        | (Chip::Bl616, Example::UartIrqLd2410c) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "uart-irq-ld2410c is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Pico2, Example::GpioIrqButton)
        | (Chip::Pico2W, Example::GpioIrqButton)
        | (Chip::Bl616, Example::GpioIrqButton) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "gpio-irq-button is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Adc1Pot)
        | (Chip::Pico2, Example::Adc1Pot)
        | (Chip::Pico2W, Example::Adc1Pot)
        | (Chip::Bl616, Example::Adc1Pot) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "adc1-pot is only available for ch32v203c8t6",
            )
            .into());
        }

        (Chip::Esp32C3, Example::Spi1Loopback)
        | (Chip::Pico2, Example::Spi1Loopback)
        | (Chip::Pico2W, Example::Spi1Loopback)
        | (Chip::Bl616, Example::Spi1Loopback) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "spi1-loopback is only available for ch32v203c8t6",
            )
            .into());
        }

        (Chip::Esp32C3, Example::Gc9a01Quirky)
        | (Chip::Pico2, Example::Gc9a01Quirky)
        | (Chip::Pico2W, Example::Gc9a01Quirky)
        | (Chip::Bl616, Example::Gc9a01Quirky) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "gc9a01-quirky is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Servo) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "servo is only available for bl616").into());
        }
        (Chip::Esp32C3, Example::FlameSsd1306) => {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "flame-ssd1306 is only available for bl616").into(),
            );
        }
        (Chip::Pico2, Example::Servo) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "servo is only available for bl616").into());
        }
        (Chip::Pico2, Example::FlameSsd1306) => {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "flame-ssd1306 is only available for bl616").into(),
            );
        }
        (Chip::Pico2W, Example::Servo) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "servo is only available for bl616").into());
        }
        (Chip::Pico2W, Example::FlameSsd1306) => {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "flame-ssd1306 is only available for bl616").into(),
            );
        }
        (Chip::Ch32v203c8t6, Example::Servo) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "servo is only available for bl616").into());
        }
        (Chip::Ch32v203c8t6, Example::FlameSsd1306) => {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "flame-ssd1306 is only available for bl616").into(),
            );
        }
        (Chip::Pico2, Example::PwmLedFade)
        | (Chip::Pico2W, Example::PwmLedFade)
        | (Chip::Bl616, Example::PwmLedFade) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "pwm-led-fade is only available for ch32v203c8t6, gd32vw553 and esp32-c3",
            )
            .into());
        }
        (Chip::Esp32C3, Example::DmaMem2mem)
        | (Chip::Pico2, Example::DmaMem2mem)
        | (Chip::Pico2W, Example::DmaMem2mem)
        | (Chip::Bl616, Example::DmaMem2mem) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "dma-mem2mem is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Spi1DmaTx)
        | (Chip::Pico2, Example::Spi1DmaTx)
        | (Chip::Pico2W, Example::Spi1DmaTx)
        | (Chip::Bl616, Example::Spi1DmaTx) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "spi1-dma-tx is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Spi1DmaIrq)
        | (Chip::Pico2, Example::Spi1DmaIrq)
        | (Chip::Pico2W, Example::Spi1DmaIrq)
        | (Chip::Bl616, Example::Spi1DmaIrq) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "spi1-dma-irq is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Spi1DmaLoopback)
        | (Chip::Pico2, Example::Spi1DmaLoopback)
        | (Chip::Pico2W, Example::Spi1DmaLoopback)
        | (Chip::Bl616, Example::Spi1DmaLoopback) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "spi1-dma-loopback is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Adc1Dma)
        | (Chip::Pico2, Example::Adc1Dma)
        | (Chip::Pico2W, Example::Adc1Dma)
        | (Chip::Bl616, Example::Adc1Dma) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "adc1-dma is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::UartDmaTx)
        | (Chip::Pico2, Example::UartDmaTx)
        | (Chip::Pico2W, Example::UartDmaTx)
        | (Chip::Bl616, Example::UartDmaTx) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "uart-dma-tx is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::UartDmaRx)
        | (Chip::Esp32C3, Example::UartDmaAsync)
        | (Chip::Esp32C3, Example::TimCapture)
        | (Chip::Esp32C3, Example::Trng)
        | (Chip::Pico2, Example::UartDmaRx)
        | (Chip::Pico2, Example::UartDmaAsync)
        | (Chip::Pico2, Example::TimCapture)
        | (Chip::Pico2W, Example::UartDmaRx)
        | (Chip::Pico2W, Example::UartDmaAsync)
        | (Chip::Pico2W, Example::TimCapture)
        | (Chip::Pico2W, Example::Trng)
        | (Chip::Bl616, Example::UartDmaRx)
        | (Chip::Bl616, Example::UartDmaAsync)
        | (Chip::Bl616, Example::TimCapture) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "uart-dma-rx is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::UartDmaIrq)
        | (Chip::Pico2, Example::UartDmaIrq)
        | (Chip::Pico2W, Example::UartDmaIrq)
        | (Chip::Bl616, Example::UartDmaIrq) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "uart-dma-irq is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::IwdgReset)
        | (Chip::Pico2, Example::IwdgReset)
        | (Chip::Pico2W, Example::IwdgReset)
        | (Chip::Bl616, Example::IwdgReset) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "iwdg-reset is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::CrcTest)
        | (Chip::Pico2, Example::CrcTest)
        | (Chip::Pico2W, Example::CrcTest)
        | (Chip::Bl616, Example::CrcTest) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "crc-test is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Tim2Capture)
        | (Chip::Pico2, Example::Tim2Capture)
        | (Chip::Pico2W, Example::Tim2Capture)
        | (Chip::Bl616, Example::Tim2Capture) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "tim2-capture is only available for ch32v203c8t6",
            )
            .into());
        }
        (Chip::Esp32C3, Example::WdgDmaSsd1306) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wdg-dma-ssd1306 is only available for bl616",
            )
            .into());
        }
        (Chip::Pico2, Example::WdgDmaSsd1306) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wdg-dma-ssd1306 is only available for bl616",
            )
            .into());
        }
        (Chip::Pico2W, Example::WdgDmaSsd1306) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wdg-dma-ssd1306 is only available for bl616",
            )
            .into());
        }
        (Chip::Ch32v203c8t6, Example::WdgDmaSsd1306) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wdg-dma-ssd1306 is only available for bl616",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Ssd1306Counter)
        | (Chip::Pico2, Example::Ssd1306Counter)
        | (Chip::Pico2W, Example::Ssd1306Counter)
        | (Chip::Ch32v203c8t6, Example::Ssd1306Counter) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "ssd1306-counter is only available for bl616",
            )
            .into());
        }
        (Chip::Esp32C3, Example::RtosSsd1306Counter)
        | (Chip::Pico2, Example::RtosSsd1306Counter)
        | (Chip::Pico2W, Example::RtosSsd1306Counter)
        | (Chip::Ch32v203c8t6, Example::RtosSsd1306Counter) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "rtos-ssd1306-counter is only available for bl616",
            )
            .into());
        }
        (Chip::Pico2W, Example::RtosHasardSmoke) | (Chip::Ch32v203c8t6, Example::RtosHasardSmoke) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "rtos-hasard-smoke is only available for bl616, esp32-c3, gd32vw553 and pico2",
            )
            .into());
        }
        (Chip::Esp32C3, Example::RtosSyncCrypto)
        | (Chip::Pico2, Example::RtosSyncCrypto)
        | (Chip::Pico2W, Example::RtosSyncCrypto)
        | (Chip::Ch32v203c8t6, Example::RtosSyncCrypto) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "rtos-sync-crypto is only available for bl616",
            )
            .into());
        }
        (Chip::Esp32C3, Example::RtosAsyncTimer)
        | (Chip::Pico2, Example::RtosAsyncTimer)
        | (Chip::Pico2W, Example::RtosAsyncTimer)
        | (Chip::Ch32v203c8t6, Example::RtosAsyncTimer) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "rtos-async-timer is only available for bl616",
            )
            .into());
        }
        (Chip::Esp32C3, Example::RtosExecutor)
        | (Chip::Pico2, Example::RtosExecutor)
        | (Chip::Pico2W, Example::RtosExecutor)
        | (Chip::Ch32v203c8t6, Example::RtosExecutor) => {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "rtos-executor is only available for bl616").into(),
            );
        }
        (Chip::Esp32C3, Example::WifiSdkRust)
        | (Chip::Pico2, Example::WifiSdkRust)
        | (Chip::Pico2W, Example::WifiSdkRust)
        | (Chip::Ch32v203c8t6, Example::WifiSdkRust) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "wifi-sdk-rust is only available for bl616 (Bouffalo SDK runtime)",
            )
            .into());
        }
        (Chip::Esp32C3, Example::AdcTemp) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "adc-temp is only available for gd32vw553").into());
        }
        (Chip::Esp32C3, Example::St7789v) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "st7789v is only available for gd32vw553").into());
        }
        (Chip::Esp32C3, Example::QuirkyAsync) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "quirky-async is only available for gd32vw553",
            )
            .into());
        }
        (Chip::Esp32C3, Example::Aes128) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "aes128 is only available for bl616").into());
        }
        (Chip::Esp32C3, Example::IrqTick) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "irq-tick is only available for bk7238").into());
        }
        (chip, Example::AsyncTick) if !matches!(chip, Chip::Bk7238) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "async-tick is only available for bk7238").into());
        }
        (chip, Example::PwmOled) if !matches!(chip, Chip::Bk7238) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "pwm-oled is only available for bk7238").into());
        }
        (Chip::Esp32C3, Example::AsyncNoatomic)
        | (Chip::Pico2, Example::AsyncNoatomic)
        | (Chip::Pico2W, Example::AsyncNoatomic)
        | (Chip::Ch32v203c8t6, Example::AsyncNoatomic)
        | (Chip::Bl616, Example::AsyncNoatomic)
        | (Chip::Gd32vw553, Example::AsyncNoatomic) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "async-noatomic is only available for bk7238").into());
        }
        (Chip::Bl616, _) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "bl616 supports only the quirky, ld2410c, gc9a01, boot-button, servo, flame-ssd1306, wdg-dma-ssd1306, trng, sha256, aes128, ssd1306-counter, rtos-ssd1306-counter, rtos-hasard-smoke, rtos-sync-crypto, rtos-async-timer, rtos-executor and wifi-sdk-rust examples",
            )
            .into());
        }
        (Chip::Gd32vw553, _) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "gd32vw553 supports only the quirky, quirky-async, st7789v, iwdg-reset, pwm-led-fade, adc-temp, gpio-irq-button, uart-dma-tx, uart-dma-rx, uart-dma-async, tim-capture and rtos-hasard-smoke examples",
            )
            .into());
        }
        (Chip::Ch32v203c8t6, _) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "ch32v203c8t6 supports only the ssd1306, i2c-irq-ssd1306, aht10, lm75a, apds9960, apds9930, vl53l0x, ld2410c, uart-irq-ld2410c, uart-dma-tx, uart-dma-rx, uart-dma-irq, iwdg-reset, tim2-capture, gpio-irq-button, adc1-pot, adc1-dma, spi1-loopback, pwm-led-fade, dma-mem2mem, spi1-dma-tx, spi1-dma-irq, spi1-dma-loopback and gc9a01-quirky examples",
            )
            .into());
        }
        (Chip::Pico2, _) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "pico2 supports only the quirky, sha256, trng, rng, hmac-sha256, crypto, otp-crypto, low-power-idle, multicore-low-power, deep-sleep, deep-sleep-alarm, deep-sleep-resume, pio-uart and rtos-hasard-smoke examples").into());
        }
        (Chip::Pico2W, _) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "pico2-w supports only the quirky and quirky-pio examples",
            )
            .into());
        }
        (Chip::Bk7238, _) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "bk7238 supports only the quirky, irq-tick, async-tick, pwm-oled and async-noatomic examples").into());
        }
        (_, Example::Crypto) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "crypto example is currently available for bl616 and pico2 only",
            )
            .into());
        }
        (_, Example::HmacSha256) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "hmac-sha256 is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::OtpCrypto) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "otp-crypto is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::LowPowerIdle) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "low-power-idle is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::MulticoreLowPower) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "multicore-low-power is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::DeepSleep) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "deep-sleep is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::DeepSleepAlarm) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "deep-sleep-alarm is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::DeepSleepResume) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "deep-sleep-resume is currently available for pico2 only",
            )
            .into());
        }

        (_, Example::PioUart) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "pio-uart is currently available for pico2 only",
            )
            .into());
        }
        (_, Example::AsyncTick) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "async-tick is only available for bk7238").into());
        }
        (_, Example::PwmOled) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "pwm-oled is only available for bk7238").into());
        }
        (_, Example::AsyncNoatomic) => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "async-noatomic is only available for bk7238").into());
        }
    };

    let root = Path::new(&args.project_name);
    fs::create_dir(root)?;

    for (relative_path, contents) in files {
        let destination = root.join(relative_path);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let contents = contents
            .replace("{{project-name}}", &args.project_name)
            .replace("{{project_name}}", &args.project_name)
            .replace("{{board_name}}", board_name);
        fs::write(destination, contents)?;
    }

    if matches!(args.chip, Chip::Ch32v203c8t6) {
        let (build, memory_x, flash_sh) = match args.example {
            Example::Aht10 => (
                include_str!("../templates/ch32v203c8t6/aht10/build.rs"),
                include_str!("../templates/ch32v203c8t6/aht10/memory.x"),
                include_str!("../templates/ch32v203c8t6/aht10/flash.sh"),
            ),
            Example::Lm75a => (
                include_str!("../templates/ch32v203c8t6/lm75a/build.rs"),
                include_str!("../templates/ch32v203c8t6/lm75a/memory.x"),
                include_str!("../templates/ch32v203c8t6/lm75a/flash.sh"),
            ),
            Example::Apds9960 => (
                include_str!("../templates/ch32v203c8t6/apds9960/build.rs"),
                include_str!("../templates/ch32v203c8t6/apds9960/memory.x"),
                include_str!("../templates/ch32v203c8t6/apds9960/flash.sh"),
            ),
            Example::Apds9930 => (
                include_str!("../templates/ch32v203c8t6/apds9930/build.rs"),
                include_str!("../templates/ch32v203c8t6/apds9930/memory.x"),
                include_str!("../templates/ch32v203c8t6/apds9930/flash.sh"),
            ),
            Example::Vl53l0x => (
                include_str!("../templates/ch32v203c8t6/vl53l0x/build.rs"),
                include_str!("../templates/ch32v203c8t6/vl53l0x/memory.x"),
                include_str!("../templates/ch32v203c8t6/vl53l0x/flash.sh"),
            ),
            Example::Ld2410c => (
                include_str!("../templates/ch32v203c8t6/ld2410c/build.rs"),
                include_str!("../templates/ch32v203c8t6/ld2410c/memory.x"),
                include_str!("../templates/ch32v203c8t6/ld2410c/flash.sh"),
            ),
            Example::I2cIrqSsd1306 => (
                include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/build.rs"),
                include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/memory.x"),
                include_str!("../templates/ch32v203c8t6/i2c-irq-ssd1306/flash.sh"),
            ),
            Example::UartIrqLd2410c => (
                include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/build.rs"),
                include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/memory.x"),
                include_str!("../templates/ch32v203c8t6/uart-irq-ld2410c/flash.sh"),
            ),
            Example::GpioIrqButton => (
                include_str!("../templates/ch32v203c8t6/gpio-irq-button/build.rs"),
                include_str!("../templates/ch32v203c8t6/gpio-irq-button/memory.x"),
                include_str!("../templates/ch32v203c8t6/gpio-irq-button/flash.sh"),
            ),
            Example::Adc1Pot => (
                include_str!("../templates/ch32v203c8t6/adc1-pot/build.rs"),
                include_str!("../templates/ch32v203c8t6/adc1-pot/memory.x"),
                include_str!("../templates/ch32v203c8t6/adc1-pot/flash.sh"),
            ),
            Example::Spi1Loopback => (
                include_str!("../templates/ch32v203c8t6/spi1-loopback/build.rs"),
                include_str!("../templates/ch32v203c8t6/spi1-loopback/memory.x"),
                include_str!("../templates/ch32v203c8t6/spi1-loopback/flash.sh"),
            ),
            Example::Gc9a01Quirky => (
                include_str!("../templates/ch32v203c8t6/gc9a01-quirky/build.rs"),
                include_str!("../templates/ch32v203c8t6/gc9a01-quirky/memory.x"),
                include_str!("../templates/ch32v203c8t6/gc9a01-quirky/flash.sh"),
            ),
            _ => (
                include_str!("../templates/ch32v203c8t6/ssd1306/build.rs"),
                include_str!("../templates/ch32v203c8t6/ssd1306/memory.x"),
                include_str!("../templates/ch32v203c8t6/ssd1306/flash.sh"),
            ),
        };
        fs::write(root.join("build.rs"), build)?;
        fs::write(root.join("memory.x"), memory_x)?;
        let script = root.join("flash.sh");
        fs::write(&script, flash_sh)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
        }
    }

    if matches!(args.chip, Chip::Bl616) {
        if !matches!(args.example, Example::WifiSdkRust) {
            let (build, memory_x, flash_sh) = match args.example {
                Example::RtosHasardSmoke => (
                    include_str!("../templates/bl616/rtos-hasard-smoke/build.rs"),
                    include_str!("../templates/bl616/rtos-hasard-smoke/memory.x"),
                    include_str!("../templates/bl616/rtos-hasard-smoke/flash.sh"),
                ),
                Example::RtosSyncCrypto => (
                    include_str!("../templates/bl616/rtos-sync-crypto/build.rs"),
                    include_str!("../templates/bl616/rtos-sync-crypto/memory.x"),
                    include_str!("../templates/bl616/rtos-sync-crypto/flash.sh"),
                ),
                Example::RtosAsyncTimer => (
                    include_str!("../templates/bl616/rtos-async-timer/build.rs"),
                    include_str!("../templates/bl616/rtos-async-timer/memory.x"),
                    include_str!("../templates/bl616/rtos-async-timer/flash.sh"),
                ),
                Example::RtosExecutor => (
                    include_str!("../templates/bl616/rtos-executor/build.rs"),
                    include_str!("../templates/bl616/rtos-executor/memory.x"),
                    include_str!("../templates/bl616/rtos-executor/flash.sh"),
                ),
                Example::RtosSsd1306Counter => (
                    include_str!("../templates/bl616/rtos-ssd1306-counter/build.rs"),
                    include_str!("../templates/bl616/rtos-ssd1306-counter/memory.x"),
                    include_str!("../templates/bl616/rtos-ssd1306-counter/flash.sh"),
                ),
                Example::Ssd1306Counter => (
                    include_str!("../templates/bl616/ssd1306-counter/build.rs"),
                    include_str!("../templates/bl616/ssd1306-counter/memory.x"),
                    include_str!("../templates/bl616/ssd1306-counter/flash.sh"),
                ),
                _ => (
                    include_str!("../templates/bl616/quirky/build.rs"),
                    include_str!("../templates/bl616/quirky/memory.x"),
                    include_str!("../templates/bl616/quirky/flash.sh"),
                ),
            };
            fs::write(root.join("build.rs"), build)?;
            fs::write(root.join("memory.x"), memory_x)?;
            let script = root.join("flash.sh");
            fs::write(&script, flash_sh)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
            }
        } else {
            // wifi-sdk-rust uses build.sh + SDK toolchain flow
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let script = root.join("build.sh");
                if script.exists() {
                    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
                }
            }
        }
    }

    if matches!(args.chip, Chip::Pico2 | Chip::Pico2W) {
        let script = root.join("flash.sh");
        let contents = match (args.chip, args.example) {
            (Chip::Pico2, Example::RtosHasardSmoke) => include_str!("../templates/pico2/rtos-hasard-smoke/flash.sh"),
            (Chip::Pico2, Example::Sha256) => include_str!("../templates/pico2/sha256/flash.sh"),
            (Chip::Pico2, Example::Trng) => include_str!("../templates/pico2/trng/flash.sh"),
            (Chip::Pico2, Example::Crypto) => include_str!("../templates/pico2/crypto/flash.sh"),
            (Chip::Pico2, Example::Rng) => include_str!("../templates/pico2/rng/flash.sh"),
            (Chip::Pico2, Example::HmacSha256) => include_str!("../templates/pico2/hmac-sha256/flash.sh"),
            (Chip::Pico2, Example::OtpCrypto) => include_str!("../templates/pico2/otp-crypto/flash.sh"),
            (Chip::Pico2, Example::LowPowerIdle) => include_str!("../templates/pico2/low-power-idle/flash.sh"),
            (Chip::Pico2, Example::MulticoreLowPower) => {
                include_str!("../templates/pico2/multicore-low-power/flash.sh")
            }
            (Chip::Pico2, Example::DeepSleep) => include_str!("../templates/pico2/deep-sleep/flash.sh"),
            (Chip::Pico2, Example::DeepSleepAlarm) => include_str!("../templates/pico2/deep-sleep-alarm/flash.sh"),
            (Chip::Pico2, Example::DeepSleepResume) => include_str!("../templates/pico2/deep-sleep-resume/flash.sh"),
            (Chip::Pico2, Example::PioUart) => include_str!("../templates/pico2/pio-uart/flash.sh"),
            (Chip::Pico2, _) => include_str!("../templates/pico2/flash.sh"),
            (Chip::Pico2W, Example::QuirkyPio) => include_str!("../templates/pico2-w/quirky-pio/flash.sh"),
            _ => include_str!("../templates/pico2-w/quirky/flash.sh"),
        };
        let contents = contents
            .replace("{{project-name}}", &args.project_name)
            .replace("{{project_name}}", &args.project_name);
        fs::write(&script, contents)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
        }
    }

    if matches!(args.chip, Chip::Gd32vw553 | Chip::Bk7238) {
        // flash.sh comes from the template file list; make it executable.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let script = root.join("flash.sh");
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
        }
    }

    let needs_quirky_asset = matches!(
        args.example,
        Example::Quirky | Example::QuirkyAsync | Example::QuirkyPio | Example::Gc9a01Quirky
    ) || (matches!(args.chip, Chip::Bl616) && matches!(args.example, Example::Gc9a01))
        || (matches!(args.chip, Chip::Gd32vw553) && matches!(args.example, Example::St7789v))
        || (matches!(args.chip, Chip::Bl616) && matches!(args.example, Example::BootButton))
        || (matches!(args.chip, Chip::Bk7238) && matches!(args.example, Example::AsyncNoatomic));
    if needs_quirky_asset {
        let assets = root.join("assets");
        fs::create_dir_all(&assets)?;
        let bytes: &[u8] = if matches!(args.chip, Chip::Bk7238) && matches!(args.example, Example::AsyncNoatomic) {
            include_bytes!("../templates/bk7238/async-noatomic/assets/quirky.png")
        } else {
            include_bytes!("../templates/esp32-c3/quirky/assets/quirky.png")
        };
        fs::write(assets.join("quirky.png"), bytes)?;
    }

    println!("Generated {} for {} / {}.", args.project_name, board_name, example_name);
    if matches!(args.chip, Chip::Bk7238) {
        println!(
            "Next: cd {} && ./flash.sh build   # or ./flash.sh to flash",
            args.project_name
        );
        println!(
            "BK7238 needs nightly Rust + build-std=core, ltchiptool and an ARM GNU toolchain (or llvm-nm/llvm-objcopy symlinks); see README.md."
        );
    } else if matches!(args.chip, Chip::Bl616) {
        println!(
            "Next: cd {} && BL_SDK_BASE=/path/to/bouffalo_sdk ./flash.sh",
            args.project_name
        );
        println!("BL616 flashing requires the Bouffalo Lab SDK: https://github.com/bouffalolab/bouffalo_sdk");
    } else {
        println!("Next: cd {} && cargo build --release", args.project_name);
    }
    Ok(())
}

fn validate_project_name(name: &str) -> Result<(), io::Error> {
    let mut chars = name.chars();
    let valid_first = chars.next().is_some_and(|ch| ch.is_ascii_alphanumeric());
    if !valid_first || !chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "project name must start with an ASCII letter or digit and contain only ASCII letters, digits, hyphens, or underscores",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Cli, validate_project_name};
    use clap::Parser;

    #[test]
    fn accepts_cargo_style_project_names() {
        assert!(validate_project_name("my-radar").is_ok());
        assert!(validate_project_name("radar_2410").is_ok());
    }

    #[test]
    fn rejects_paths_and_empty_names() {
        assert!(validate_project_name("").is_err());
        assert!(validate_project_name("../radar").is_err());
        assert!(validate_project_name("radar/project").is_err());
    }

    #[test]
    fn accepts_ssd1306_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-display",
                "--chip",
                "esp32-c3",
                "--example",
                "ssd1306",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_ssd1306_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-display",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "ssd1306",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_aht10_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-sensor",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "aht10",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_lm75a_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-temp",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "lm75a",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_apds9960_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-prox",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "apds9960",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_apds9930_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-light",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "apds9930",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_vl53l0x_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-tof",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "vl53l0x",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_ch32v203c8t6_ld2410c_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-ch32-radar",
                "--chip",
                "ch32v203c8t6",
                "--example",
                "ld2410c",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_gc9a01_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-display",
                "--chip",
                "esp32-c3",
                "--example",
                "gc9a01",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_esp32c3_adc1_example() {
        assert!(
            Cli::try_parse_from(["hasard-cli", "new", "my-adc", "--chip", "esp32-c3", "--example", "adc1",]).is_ok()
        );
    }

    #[test]
    fn accepts_pico2w_quirky_pio_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-quirky",
                "--chip",
                "pico2-w",
                "--example",
                "quirky-pio",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_bl616_wifi_sdk_rust_example() {
        let cli = Cli::try_parse_from([
            "hasard-cli",
            "new",
            "demo",
            "--chip",
            "bl616",
            "--example",
            "wifi-sdk-rust",
        ])
        .expect("wifi-sdk-rust should parse");
        match cli.command {
            crate::Command::New(args) => {
                assert!(matches!(args.chip, crate::Chip::Bl616));
                assert!(matches!(args.example, crate::Example::WifiSdkRust));
            }
            crate::Command::Quirky => panic!("expected new"),
        }
    }

    #[test]
    fn accepts_gd32vw553_quirky_example() {
        for chip in ["gd32vw553", "gd32vw55x"] {
            for example in ["quirky", "quirky-async"] {
                assert!(
                    Cli::try_parse_from([
                        "hasard-cli",
                        "new",
                        "my-gd32vw553-quirky",
                        "--chip",
                        chip,
                        "--example",
                        example,
                    ])
                    .is_ok()
                );
            }
        }
    }

    #[test]
    fn accepts_bk7238_quirky_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-bk7238-quirky",
                "--chip",
                "bk7238",
                "--example",
                "quirky",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_bk7238_irq_tick_example() {
        assert!(
            Cli::try_parse_from([
                "hasard-cli",
                "new",
                "my-bk7238-irq",
                "--chip",
                "bk7238",
                "--example",
                "irq-tick",
            ])
            .is_ok()
        );
    }

    #[test]
    fn accepts_bl616_quirky_example() {
        for chip in ["bl616", "bl61x"] {
            assert!(
                Cli::try_parse_from([
                    "hasard-cli",
                    "new",
                    "my-bl616-quirky",
                    "--chip",
                    chip,
                    "--example",
                    "quirky",
                ])
                .is_ok()
            );
        }
    }
}
