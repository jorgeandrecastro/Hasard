//! Time units shared with the Hazard3 ecosystem.

#[derive(Eq, PartialEq, Ord, PartialOrd, Clone, Copy, Debug, Default)]
pub struct Hertz(pub u32);

#[cfg(feature = "time")]
pub use hazard3_time::{
    Duration, Instant, Ticker, TimeoutError, Timer,
};

impl Hertz {
    pub const fn hz(hertz: u32) -> Self {
        Self(hertz)
    }

    pub const fn khz(kilohertz: u32) -> Self {
        Self(kilohertz * 1_000)
    }

    pub const fn mhz(megahertz: u32) -> Self {
        Self(megahertz * 1_000_000)
    }
}

pub const fn hz(hertz: u32) -> Hertz {
    Hertz::hz(hertz)
}

pub const fn khz(kilohertz: u32) -> Hertz {
    Hertz::khz(kilohertz)
}

pub const fn mhz(megahertz: u32) -> Hertz {
    Hertz::mhz(megahertz)
}
