pub use riscv::interrupt::Exception;
pub use riscv::interrupt::Interrupt as CoreInterrupt;
pub use riscv::{
    interrupt::{disable, enable, free, nested},
    ExceptionNumber, HartIdNumber, InterruptNumber, PriorityNumber,
};
pub type Trap = riscv::interrupt::Trap<CoreInterrupt, Exception>;
#[doc = r" Retrieves the cause of a trap in the current hart."]
#[doc = r""]
#[doc = r" If the raw cause is not a valid interrupt or exception for the target, it returns an error."]
#[inline]
pub fn try_cause() -> riscv::result::Result<Trap> {
    riscv::interrupt::try_cause()
}
#[doc = r" Retrieves the cause of a trap in the current hart (machine mode)."]
#[doc = r""]
#[doc = r" If the raw cause is not a valid interrupt or exception for the target, it panics."]
#[inline]
pub fn cause() -> Trap {
    try_cause().unwrap()
}
#[doc = r" External interrupts. These interrupts are handled by the external peripherals."]
# [riscv :: pac_enum (unsafe ExternalInterruptNumber)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalInterrupt {
    #[doc = "16 - BMX_MCU_BUS_ERR interrupt (CLIC line 16)"]
    BMX_MCU_BUS_ERR = 16,
    #[doc = "17 - BMX_MCU_TO interrupt (CLIC line 17)"]
    BMX_MCU_TO = 17,
    #[doc = "18 - DBI interrupt (CLIC line 18)"]
    DBI = 18,
    #[doc = "19 - SDU_SOFT_RST interrupt (CLIC line 19)"]
    SDU_SOFT_RST = 19,
    #[doc = "20 - AUDIO interrupt (CLIC line 20)"]
    AUDIO = 20,
    #[doc = "21 - RF_TOP_INT0 interrupt (CLIC line 21)"]
    RF_TOP_INT0 = 21,
    #[doc = "22 - RF_TOP_INT1 interrupt (CLIC line 22)"]
    RF_TOP_INT1 = 22,
    #[doc = "23 - SDIO interrupt (CLIC line 23)"]
    SDIO = 23,
    #[doc = "24 - WIFI_TBTT_SLEEP interrupt (CLIC line 24)"]
    WIFI_TBTT_SLEEP = 24,
    #[doc = "25 - SEC_ENG_ID1_SHA_AES_TRNG_PKA_GMAC interrupt (CLIC line 25)"]
    SEC_ENG_ID1_SHA_AES_TRNG_PKA_GMAC = 25,
    #[doc = "26 - SEC_ENG_ID0_SHA_AES_TRNG_PKA_GMAC interrupt (CLIC line 26)"]
    SEC_ENG_ID0_SHA_AES_TRNG_PKA_GMAC = 26,
    #[doc = "27 - SEC_ENG_ID1_CDET interrupt (CLIC line 27)"]
    SEC_ENG_ID1_CDET = 27,
    #[doc = "28 - SEC_ENG_ID0_CDET interrupt (CLIC line 28)"]
    SEC_ENG_ID0_CDET = 28,
    #[doc = "29 - SF_CTRL_ID1 interrupt (CLIC line 29)"]
    SF_CTRL_ID1 = 29,
    #[doc = "30 - SF_CTRL_ID0 interrupt (CLIC line 30)"]
    SF_CTRL_ID0 = 30,
    #[doc = "31 - DMA0_ALL interrupt (CLIC line 31)"]
    DMA0_ALL = 31,
    #[doc = "32 - DVP2BUS_INT0 interrupt (CLIC line 32)"]
    DVP2BUS_INT0 = 32,
    #[doc = "33 - SDH interrupt (CLIC line 33)"]
    SDH = 33,
    #[doc = "34 - DVP2BUS_INT1 interrupt (CLIC line 34)"]
    DVP2BUS_INT1 = 34,
    #[doc = "35 - WIFI_TBTT_WAKEUP interrupt (CLIC line 35)"]
    WIFI_TBTT_WAKEUP = 35,
    #[doc = "36 - IRRX interrupt (CLIC line 36)"]
    IRRX = 36,
    #[doc = "37 - USB interrupt (CLIC line 37)"]
    USB = 37,
    #[doc = "38 - AUPDM interrupt (CLIC line 38)"]
    AUPDM = 38,
    #[doc = "39 - MJPEG interrupt (CLIC line 39)"]
    MJPEG = 39,
    #[doc = "40 - EMAC interrupt (CLIC line 40)"]
    EMAC = 40,
    #[doc = "41 - GPADC_DMA interrupt (CLIC line 41)"]
    GPADC_DMA = 41,
    #[doc = "42 - EFUSE interrupt (CLIC line 42)"]
    EFUSE = 42,
    #[doc = "43 - SPI0 interrupt (CLIC line 43)"]
    SPI0 = 43,
    #[doc = "44 - UART0 interrupt (CLIC line 44)"]
    UART0 = 44,
    #[doc = "45 - UART1 interrupt (CLIC line 45)"]
    UART1 = 45,
    #[doc = "47 - GPIO_DMA interrupt (CLIC line 47)"]
    GPIO_DMA = 47,
    #[doc = "48 - I2C0 interrupt (CLIC line 48)"]
    I2C0 = 48,
    #[doc = "49 - PWM interrupt (CLIC line 49)"]
    PWM = 49,
    #[doc = "52 - TIMER0_CH0 interrupt (CLIC line 52)"]
    TIMER0_CH0 = 52,
    #[doc = "53 - TIMER0_CH1 interrupt (CLIC line 53)"]
    TIMER0_CH1 = 53,
    #[doc = "54 - TIMER0_WDT interrupt (CLIC line 54)"]
    TIMER0_WDT = 54,
    #[doc = "55 - I2C1 interrupt (CLIC line 55)"]
    I2C1 = 55,
    #[doc = "56 - I2S interrupt (CLIC line 56)"]
    I2S = 56,
    #[doc = "57 - ANA_OCP_OUT_TO_CPU_0 interrupt (CLIC line 57)"]
    ANA_OCP_OUT_TO_CPU_0 = 57,
    #[doc = "58 - ANA_OCP_OUT_TO_CPU_1 interrupt (CLIC line 58)"]
    ANA_OCP_OUT_TO_CPU_1 = 58,
    #[doc = "59 - XTAL_RDY_SCAN interrupt (CLIC line 59)"]
    XTAL_RDY_SCAN = 59,
    #[doc = "60 - GPIO_INT0 interrupt (CLIC line 60)"]
    GPIO_INT0 = 60,
    #[doc = "61 - DM interrupt (CLIC line 61)"]
    DM = 61,
    #[doc = "62 - BT interrupt (CLIC line 62)"]
    BT = 62,
    #[doc = "63 - M154_REQ_ACK interrupt (CLIC line 63)"]
    M154_REQ_ACK = 63,
    #[doc = "64 - M154_INT interrupt (CLIC line 64)"]
    M154_INT = 64,
    #[doc = "65 - M154_AES interrupt (CLIC line 65)"]
    M154_AES = 65,
    #[doc = "66 - PDS_WAKEUP interrupt (CLIC line 66)"]
    PDS_WAKEUP = 66,
    #[doc = "67 - HBN_OUT0 interrupt (CLIC line 67)"]
    HBN_OUT0 = 67,
    #[doc = "68 - HBN_OUT1 interrupt (CLIC line 68)"]
    HBN_OUT1 = 68,
    #[doc = "69 - BOD interrupt (CLIC line 69)"]
    BOD = 69,
    #[doc = "70 - WIFI interrupt (CLIC line 70)"]
    WIFI = 70,
    #[doc = "71 - BZ_PHY_INT interrupt (CLIC line 71)"]
    BZ_PHY_INT = 71,
    #[doc = "72 - BLE interrupt (CLIC line 72)"]
    BLE = 72,
    #[doc = "73 - MAC_INT_TIMER interrupt (CLIC line 73)"]
    MAC_INT_TIMER = 73,
    #[doc = "74 - MAC_INT_MISC interrupt (CLIC line 74)"]
    MAC_INT_MISC = 74,
    #[doc = "75 - MAC_INT_RX_TRIGGER interrupt (CLIC line 75)"]
    MAC_INT_RX_TRIGGER = 75,
    #[doc = "76 - MAC_INT_TX_TRIGGER interrupt (CLIC line 76)"]
    MAC_INT_TX_TRIGGER = 76,
    #[doc = "77 - MAC_INT_GEN interrupt (CLIC line 77)"]
    MAC_INT_GEN = 77,
    #[doc = "78 - MAC_INT_PROT_TRIGGER interrupt (CLIC line 78)"]
    MAC_INT_PROT_TRIGGER = 78,
    #[doc = "79 - WIFI_IPC interrupt (CLIC line 79)"]
    WIFI_IPC = 79,
}
