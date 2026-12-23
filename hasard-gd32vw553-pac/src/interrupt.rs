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
    #[doc = "19 - window watchdog timer interrupt"]
    WWDGT = 19,
    #[doc = "20 - LVD through EXTI line detect interrupt"]
    LVD = 20,
    #[doc = "21 - tamper and timestamp through EXTI line detect"]
    TAMPER_STAMP = 21,
    #[doc = "22 - RTC wakeup through EXTI line interrupt"]
    RTC_WKUP = 22,
    #[doc = "23 - FMC interrupt"]
    FMC = 23,
    #[doc = "24 - RCU interrupt"]
    RCU = 24,
    #[doc = "25 - EXTI line 0 interrupts"]
    EXTI0 = 25,
    #[doc = "26 - EXTI line 1 interrupts"]
    EXTI1 = 26,
    #[doc = "27 - EXTI line 2 interrupts"]
    EXTI2 = 27,
    #[doc = "28 - EXTI line 3 interrupts"]
    EXTI3 = 28,
    #[doc = "29 - EXTI line 4 interrupts"]
    EXTI4 = 29,
    #[doc = "30 - DMA channel0 Interrupt"]
    DMA_Channel0 = 30,
    #[doc = "31 - DMA channel1 Interrupt"]
    DMA_Channel1 = 31,
    #[doc = "32 - DMA channel2 interrupt"]
    DMA_Channel2 = 32,
    #[doc = "33 - DMA channel3 interrupt"]
    DMA_Channel3 = 33,
    #[doc = "34 - DMA channel4 interrupt"]
    DMA_Channel4 = 34,
    #[doc = "35 - DMA channel5 interrupt"]
    DMA_Channel5 = 35,
    #[doc = "36 - DMA channel6 interrupt"]
    DMA_Channel6 = 36,
    #[doc = "37 - DMA channel7 interrupt"]
    DMA_Channel7 = 37,
    #[doc = "38 - ADC interrupt"]
    ADC = 38,
    #[doc = "42 - EXTI\\[9:5\\] interrupts"]
    EXTI5_9 = 42,
    #[doc = "43 - TIMER0 break interrupts"]
    TIMER0_BRK = 43,
    #[doc = "44 - TIMER0 update interrupts"]
    TIMER0_UP = 44,
    #[doc = "45 - TIMER0 commutation interrupts"]
    TIMER0_CMT = 45,
    #[doc = "46 - TIMER0 channel capture compare interrupt"]
    TIMER0_Channel = 46,
    #[doc = "47 - TIMER1 interrupt"]
    TIMER1 = 47,
    #[doc = "48 - TIMER2 interrupt"]
    TIMER2 = 48,
    #[doc = "50 - I2C0 event interrupt"]
    I2C0_EV = 50,
    #[doc = "51 - I2C0 error interrupt"]
    I2C0_ER = 51,
    #[doc = "52 - I2C1 event interrupt"]
    I2C1_EV = 52,
    #[doc = "53 - I2C1 error interrupt"]
    I2C1_ER = 53,
    #[doc = "54 - SPI interrupt"]
    SPI = 54,
    #[doc = "56 - USART0 interrupt"]
    USART0 = 56,
    #[doc = "57 - UART1 interrupt"]
    UART1 = 57,
    #[doc = "58 - UART2 interrupt"]
    UART2 = 58,
    #[doc = "59 - EXTI\\[15:10\\] interrupts"]
    EXTI10_15 = 59,
    #[doc = "60 - RTC alarm interrupt"]
    RTC_Alarm = 60,
    #[doc = "61 - VLVDF interrupt"]
    VLVDF = 61,
    #[doc = "63 - TIMER15 global interrupt"]
    TIMER15 = 63,
    #[doc = "64 - TIMER16 global interrupt"]
    TIMER16 = 64,
    #[doc = "70 - I2C0 Wakeup interrupt"]
    I2C0_WKUP = 70,
    #[doc = "71 - USART0 Wakeup"]
    USART0_WKUP = 71,
    #[doc = "73 - TIMER5 global interrupt"]
    TIMER5 = 73,
    #[doc = "74 - WIFI Protocol trigger interrupt"]
    WIFI_TRIGGER = 74,
    #[doc = "75 - WIFI MAC interrupt"]
    WIFI_MAC = 75,
    #[doc = "76 - WIFI Tx interrupt"]
    WIFI_TX = 76,
    #[doc = "77 - WIFI Rx interrupt"]
    WIFI_RX = 77,
    #[doc = "83 - LA interrupt"]
    LA = 83,
    #[doc = "84 - WIFI wakeup"]
    WIFI_WKUP = 84,
    #[doc = "85 - BLE wakeup"]
    BLE_WKUP = 85,
    #[doc = "86 - Platform wake interrupt"]
    PLATFORM_WAKE = 86,
    #[doc = "87 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP0 = 87,
    #[doc = "88 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP1 = 88,
    #[doc = "89 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP2 = 89,
    #[doc = "90 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP3 = 90,
    #[doc = "91 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP4 = 91,
    #[doc = "92 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP5 = 92,
    #[doc = "93 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP6 = 93,
    #[doc = "94 - ISO Bluetooth TimeStamp interrupt0"]
    ISO_BT_STAMP7 = 94,
    #[doc = "95 - PMU interrupt"]
    PMU = 95,
    #[doc = "98 - CAU interrupt"]
    CAU = 98,
    #[doc = "99 - HAU and TRNG interrupt"]
    HAU_TRNG = 99,
    #[doc = "101 - WIFI global interrupt"]
    WIFI_INT = 101,
    #[doc = "102 - SW triggered interrupt"]
    WIFI_SW_TRIG = 102,
    #[doc = "103 - Fine Timer Target interrupt"]
    WIFI_FINE_TIMER_TARGET = 103,
    #[doc = "104 - Timestamp Target 1 interrupt"]
    WIFI_STAMP_TARGET1 = 104,
    #[doc = "105 - Timestamp Target 2 interrupt"]
    WIFI_STAMP_TARGET2 = 105,
    #[doc = "106 - Timestamp Target 3 interrupt"]
    WIFI_STAMP_TARGET3 = 106,
    #[doc = "107 - Encryption engine interrupt"]
    WIFI_ENCRYPTION_ENGINE = 107,
    #[doc = "108 - Sleep Mode interrupt"]
    WIFI_SLEEP_MODE = 108,
    #[doc = "109 - Half Slot interrupt"]
    WIFI_HALF_SLOT = 109,
    #[doc = "110 - FIFO Activity interrupt"]
    WIFI_FIFO_ACTIVITY = 110,
    #[doc = "111 - Error interrupt"]
    WIFI_ERROR = 111,
    #[doc = "112 - Frequency Selection interrupt"]
    WIFI_FREQ_SELECT = 112,
    #[doc = "113 - EFUSE global interrupt"]
    EFUSE = 113,
    #[doc = "114 - QSPI global interrupt"]
    QSPI = 114,
    #[doc = "115 - PKCAU global interrupt"]
    PKCAU = 115,
}
