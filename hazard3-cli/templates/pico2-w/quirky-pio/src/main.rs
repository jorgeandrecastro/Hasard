//! PIO driver for ST7789V LCD controllers (4-wire SPI, write-only).
//!
//! thanks for using the hazard3 async ecosystem
//!
//! The PIO state machine generates SCK (side-set) and MOSI (OUT pin), SPI mode 0,
//! MSB first, 8 bits per FIFO word. `DC`, `CS` and `RST` are plain GPIOs: the driver
//! waits for the state machine to drain (TX stall) before toggling them.

use hazard3_hal_internal::Peri;
use hazard3_rp::clocks::clk_sys_freq;
use hazard3_rp::dma;
use hazard3_rp::gpio::{Level, Output};
use hazard3_rp::mode;
use hazard3_rp::pio::program::{Assembler, OutDestination, SideSet};
use hazard3_rp::pio::{
    Common, Config, Direction, FifoJoin, Instance, LoadedProgram, PioPin, ShiftConfig, ShiftDirection, StateMachine,
};
use hazard3_time::Timer;

pub const WELCOME_MSG: &str = "thanks for using the hazard3 async ecosystem";

// ST7789V commands
const SWRESET: u8 = 0x01;
const SLPOUT: u8 = 0x11;
const NORON: u8 = 0x13;
const INVON: u8 = 0x21;
const DISPON: u8 = 0x29;
const CASET: u8 = 0x2A;
const RASET: u8 = 0x2B;
const RAMWR: u8 = 0x2C;
const MADCTL: u8 = 0x36;
const COLMOD: u8 = 0x3A;

/// MADCTL: BGR colour order.
pub const MADCTL_BGR: u8 = 0x08;
/// MADCTL: row/column exchange.
pub const MADCTL_MV: u8 = 0x20;
/// MADCTL: column address order.
pub const MADCTL_MX: u8 = 0x40;
/// MADCTL: row address order.
pub const MADCTL_MY: u8 = 0x80;

/// PIO cycles per SPI bit (one `out`, one `nop`).
const CYCLES_PER_BIT: u64 = 2;

/// Panel geometry and orientation.
#[derive(Clone, Copy, Debug)]
pub struct DisplayConfig {
    /// Visible width in pixels.
    pub width: u16,
    /// Visible height in pixels.
    pub height: u16,
    /// Column offset of the visible area inside the controller RAM.
    pub x_offset: u16,
    /// Row offset of the visible area inside the controller RAM.
    pub y_offset: u16,
    /// Value written to MADCTL (orientation, RGB/BGR order).
    pub madctl: u8,
    /// Send INVON (most IPS panels need it).
    pub invert: bool,
}

impl DisplayConfig {
    /// 240x240 IPS panel (typical 1.3"/1.54" modules), no offset.
    pub const fn square_240() -> Self {
        Self {
            width: 240,
            height: 240,
            x_offset: 0,
            y_offset: 0,
            madctl: 0x00,
            invert: true,
        }
    }

    /// 240x320 panel.
    pub const fn rect_240x320() -> Self {
        Self {
            width: 240,
            height: 320,
            x_offset: 0,
            y_offset: 0,
            madctl: 0x00,
            invert: true,
        }
    }
}

/// This struct represents an ST7789V PIO program (loaded in instruction memory).
pub struct PioSt7789vProgram<'a, PIO: Instance> {
    prg: LoadedProgram<'a, PIO>,
}

impl<'a, PIO: Instance> PioSt7789vProgram<'a, PIO> {
    /// Load the program into the given PIO.
    pub fn new(common: &mut Common<'a, PIO>) -> Self {
        // SCK is side-set bit 0.
        let side_set = SideSet::new(false, 1, false);
        let mut a: Assembler<32> = Assembler::new_with_side_set(side_set);

        // SCK low + data out, then SCK high (sampled by the display on the rising edge).
        a.out_with_side_set(OutDestination::PINS, 1, 0);
        a.nop_with_side_set(1);

        let prg = a.assemble_program();
        Self {
            prg: common.load_program(&prg),
        }
    }
}

/// PIO backed ST7789V driver.
pub struct PioSt7789v<'d, PIO: Instance, const SM: usize> {
    sm: StateMachine<'d, PIO, SM>,
    dc: Output<'d>,
    cs: Output<'d>,
    rst: Option<Output<'d>>,
    display: DisplayConfig,
}

impl<'d, PIO: Instance, const SM: usize> PioSt7789v<'d, PIO, SM> {
    /// Configure a state machine to drive the display.
    ///
    /// `freq_hz` is the SPI clock (the ST7789V accepts up to ~62 MHz for writes;
    /// start around 20-25 MHz when wiring is on a breadboard).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        common: &mut Common<'d, PIO>,
        mut sm: StateMachine<'d, PIO, SM>,
        clk: Peri<'d, impl PioPin + 'd>,
        mosi: Peri<'d, impl PioPin + 'd>,
        dc: Output<'d>,
        mut cs: Output<'d>,
        rst: Option<Output<'d>>,
        program: &PioSt7789vProgram<'d, PIO>,
        display: DisplayConfig,
        freq_hz: u32,
    ) -> Self {
        let clk = common.make_pio_pin(clk);
        let mosi = common.make_pio_pin(mosi);

        let mut cfg = Config::default();
        cfg.use_program(&program.prg, &[&clk]);
        cfg.set_out_pins(&[&mosi]);
        cfg.shift_out = ShiftConfig {
            threshold: 8,
            direction: ShiftDirection::Left,
            auto_fill: true,
        };
        cfg.fifo_join = FifoJoin::TxOnly;

        let div_x256 = (clk_sys_freq() as u64 * 256) / (freq_hz as u64 * CYCLES_PER_BIT);
        cfg.clock_divider_x256 = (div_x256 as u32).max(1 << 8);

        sm.set_config(&cfg);
        sm.set_pin_dirs(Direction::Out, &[&clk, &mosi]);
        sm.set_pins(Level::Low, &[&clk, &mosi]);
        sm.set_enable(true);

        cs.set_high();

        Self {
            sm,
            dc,
            cs,
            rst,
            display,
        }
    }

    /// Panel configuration.
    pub fn display_config(&self) -> DisplayConfig {
        self.display
    }

    // ------------------------------------------------------------------
    // Low level
    // ------------------------------------------------------------------

    #[inline]
    fn push_byte(&mut self, b: u8) {
        // Shift-left OSR: the byte must sit in the top 8 bits.
        let tx = self.sm.tx();
        while !tx.try_push((b as u32) << 24) {}
    }

    /// Wait until every queued bit has been clocked out.
    fn flush(&mut self) {
        let tx = self.sm.tx();
        // Clear the sticky flag, then wait for the SM to stall on an empty FIFO again.
        let _ = tx.stalled();
        while !tx.stalled() {}
    }

    /// CS low, send `cmd` in command mode, then switch to data mode.
    fn start(&mut self, cmd: u8) {
        self.cs.set_low();
        self.dc.set_low();
        self.push_byte(cmd);
        self.flush();
        self.dc.set_high();
    }

    fn end(&mut self) {
        self.flush();
        self.cs.set_high();
    }

    // ------------------------------------------------------------------
    // Commands
    // ------------------------------------------------------------------

    /// Send a command followed by its parameters.
    pub fn write_command(&mut self, cmd: u8, data: &[u8]) {
        self.start(cmd);
        for &b in data {
            self.push_byte(b);
        }
        self.end();
    }

    /// Hardware reset (if a RST pin was given), then the init sequence.
    pub async fn init(&mut self) {
        if let Some(rst) = self.rst.as_mut() {
            rst.set_high();
            Timer::after_millis(10).await;
            rst.set_low();
            Timer::after_millis(10).await;
            rst.set_high();
            Timer::after_millis(120).await;
        }

        self.write_command(SWRESET, &[]);
        Timer::after_millis(150).await;

        self.write_command(SLPOUT, &[]);
        Timer::after_millis(120).await;

        self.write_command(COLMOD, &[0x55]); // 16 bits/pixel (RGB565)
        self.write_command(MADCTL, &[self.display.madctl]);
        if self.display.invert {
            self.write_command(INVON, &[]);
        }
        self.write_command(NORON, &[]);
        Timer::after_millis(10).await;

        self.write_command(DISPON, &[]);
        Timer::after_millis(120).await;
    }

    /// Set the drawing window (inclusive coordinates, in visible-area pixels).
    pub fn set_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) {
        let (x0, x1) = (x0 + self.display.x_offset, x1 + self.display.x_offset);
        let (y0, y1) = (y0 + self.display.y_offset, y1 + self.display.y_offset);
        self.write_command(CASET, &[(x0 >> 8) as u8, x0 as u8, (x1 >> 8) as u8, x1 as u8]);
        self.write_command(RASET, &[(y0 >> 8) as u8, y0 as u8, (y1 >> 8) as u8, y1 as u8]);
    }

    // ------------------------------------------------------------------
    // Pixels (RGB565)
    // ------------------------------------------------------------------

    /// Fill a rectangle with one RGB565 colour.
    pub fn fill_rect(&mut self, x0: u16, y0: u16, x1: u16, y1: u16, color: u16) {
        self.set_window(x0, y0, x1, y1);
        self.start(RAMWR);
        let n = (x1 - x0 + 1) as u32 * (y1 - y0 + 1) as u32;
        let (hi, lo) = ((color >> 8) as u8, color as u8);
        for _ in 0..n {
            self.push_byte(hi);
            self.push_byte(lo);
        }
        self.end();
    }

    /// Fill the whole screen.
    pub fn fill_screen(&mut self, color: u16) {
        self.fill_rect(0, 0, self.display.width - 1, self.display.height - 1, color);
    }

    /// Write RGB565 pixels (row by row) into the given window. Blocking.
    pub fn write_pixels(&mut self, x0: u16, y0: u16, x1: u16, y1: u16, pixels: &[u16]) {
        self.set_window(x0, y0, x1, y1);
        self.start(RAMWR);
        for &p in pixels {
            self.push_byte((p >> 8) as u8);
            self.push_byte(p as u8);
        }
        self.end();
    }

    /// Write raw big-endian RGB565 bytes into the given window using DMA.
    ///
    /// Relies on 8-bit DMA writes being replicated across the TX FIFO word, so the
    /// byte ends up in the top lane used by the shift-left OSR.
    pub async fn write_pixels_dma(
        &mut self,
        ch: &mut dma::Channel<'_, mode::Async>,
        x0: u16,
        y0: u16,
        x1: u16,
        y1: u16,
        bytes: &[u8],
    ) {
        self.set_window(x0, y0, x1, y1);
        self.start(RAMWR);
        self.sm.tx().dma_push(ch, bytes, false).await;
        self.end();
    }
}