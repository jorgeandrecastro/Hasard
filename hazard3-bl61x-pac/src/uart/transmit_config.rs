#[doc = "Register `transmit_config` reader"]
pub type R = crate::R<TransmitConfigSpec>;
#[doc = "Register `transmit_config` writer"]
pub type W = crate::W<TransmitConfigSpec>;
#[doc = "Enable transmit function\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    #[doc = "1: Enable UART receive function signal"]
    Enable = 1,
    #[doc = "0: Disable UART receive function signal"]
    Disable = 0,
}
impl From<Function> for bool {
    #[inline(always)]
    fn from(variant: Function) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `function` reader - Enable transmit function"]
pub type FunctionR = crate::BitReader<Function>;
impl FunctionR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Function {
        match self.bits {
            true => Function::Enable,
            false => Function::Disable,
        }
    }
    #[doc = "Enable UART receive function signal"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Function::Enable
    }
    #[doc = "Disable UART receive function signal"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Function::Disable
    }
}
#[doc = "Field `function` writer - Enable transmit function"]
pub type FunctionW<'a, REG> = crate::BitWriter<'a, REG, Function>;
impl<'a, REG> FunctionW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable UART receive function signal"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Function::Enable)
    }
    #[doc = "Disable UART receive function signal"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Function::Disable)
    }
}
#[doc = "Enable Clear-to-Send flow control signal\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cts {
    #[doc = "1: Enable Clear-to-Send flow control signal"]
    Enable = 1,
    #[doc = "0: Disable Clear-to-Send flow control signal"]
    Disable = 0,
}
impl From<Cts> for bool {
    #[inline(always)]
    fn from(variant: Cts) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `cts` reader - Enable Clear-to-Send flow control signal"]
pub type CtsR = crate::BitReader<Cts>;
impl CtsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cts {
        match self.bits {
            true => Cts::Enable,
            false => Cts::Disable,
        }
    }
    #[doc = "Enable Clear-to-Send flow control signal"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Cts::Enable
    }
    #[doc = "Disable Clear-to-Send flow control signal"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Cts::Disable
    }
}
#[doc = "Field `cts` writer - Enable Clear-to-Send flow control signal"]
pub type CtsW<'a, REG> = crate::BitWriter<'a, REG, Cts>;
impl<'a, REG> CtsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable Clear-to-Send flow control signal"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Cts::Enable)
    }
    #[doc = "Disable Clear-to-Send flow control signal"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Cts::Disable)
    }
}
#[doc = "Enable freerun mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freerun {
    #[doc = "1: Enable freerun mode"]
    Enable = 1,
    #[doc = "0: Disable freerun mode"]
    Disable = 0,
}
impl From<Freerun> for bool {
    #[inline(always)]
    fn from(variant: Freerun) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `freerun` reader - Enable freerun mode"]
pub type FreerunR = crate::BitReader<Freerun>;
impl FreerunR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Freerun {
        match self.bits {
            true => Freerun::Enable,
            false => Freerun::Disable,
        }
    }
    #[doc = "Enable freerun mode"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Freerun::Enable
    }
    #[doc = "Disable freerun mode"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Freerun::Disable
    }
}
#[doc = "Field `freerun` writer - Enable freerun mode"]
pub type FreerunW<'a, REG> = crate::BitWriter<'a, REG, Freerun>;
impl<'a, REG> FreerunW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable freerun mode"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Freerun::Enable)
    }
    #[doc = "Disable freerun mode"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Freerun::Disable)
    }
}
#[doc = "Local Interconnect Network protocol enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinTransmit {
    #[doc = "1: Enable Local Interconnect Network protocol"]
    Enable = 1,
    #[doc = "0: Disable Local Interconnect Network protocol"]
    Disable = 0,
}
impl From<LinTransmit> for bool {
    #[inline(always)]
    fn from(variant: LinTransmit) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `lin_transmit` reader - Local Interconnect Network protocol enable"]
pub type LinTransmitR = crate::BitReader<LinTransmit>;
impl LinTransmitR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> LinTransmit {
        match self.bits {
            true => LinTransmit::Enable,
            false => LinTransmit::Disable,
        }
    }
    #[doc = "Enable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LinTransmit::Enable
    }
    #[doc = "Disable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == LinTransmit::Disable
    }
}
#[doc = "Field `lin_transmit` writer - Local Interconnect Network protocol enable"]
pub type LinTransmitW<'a, REG> = crate::BitWriter<'a, REG, LinTransmit>;
impl<'a, REG> LinTransmitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(LinTransmit::Enable)
    }
    #[doc = "Disable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(LinTransmit::Disable)
    }
}
#[doc = "Enable transmit parity check\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParityEnable {
    #[doc = "1: Enable transmit parity check"]
    Enable = 1,
    #[doc = "0: Disable transmit parity check"]
    Disable = 0,
}
impl From<ParityEnable> for bool {
    #[inline(always)]
    fn from(variant: ParityEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `parity_enable` reader - Enable transmit parity check"]
pub type ParityEnableR = crate::BitReader<ParityEnable>;
impl ParityEnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ParityEnable {
        match self.bits {
            true => ParityEnable::Enable,
            false => ParityEnable::Disable,
        }
    }
    #[doc = "Enable transmit parity check"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == ParityEnable::Enable
    }
    #[doc = "Disable transmit parity check"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == ParityEnable::Disable
    }
}
#[doc = "Field `parity_enable` writer - Enable transmit parity check"]
pub type ParityEnableW<'a, REG> = crate::BitWriter<'a, REG, ParityEnable>;
impl<'a, REG> ParityEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable transmit parity check"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(ParityEnable::Enable)
    }
    #[doc = "Disable transmit parity check"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(ParityEnable::Disable)
    }
}
#[doc = "Select transmit parity mode if enabled\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParityMode {
    #[doc = "1: Odd parity if `parity_enable` is set"]
    Odd = 1,
    #[doc = "0: Even parity if `parity_enable` is set"]
    Even = 0,
}
impl From<ParityMode> for bool {
    #[inline(always)]
    fn from(variant: ParityMode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `parity_mode` reader - Select transmit parity mode if enabled"]
pub type ParityModeR = crate::BitReader<ParityMode>;
impl ParityModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ParityMode {
        match self.bits {
            true => ParityMode::Odd,
            false => ParityMode::Even,
        }
    }
    #[doc = "Odd parity if `parity_enable` is set"]
    #[inline(always)]
    pub fn is_odd(&self) -> bool {
        *self == ParityMode::Odd
    }
    #[doc = "Even parity if `parity_enable` is set"]
    #[inline(always)]
    pub fn is_even(&self) -> bool {
        *self == ParityMode::Even
    }
}
#[doc = "Field `parity_mode` writer - Select transmit parity mode if enabled"]
pub type ParityModeW<'a, REG> = crate::BitWriter<'a, REG, ParityMode>;
impl<'a, REG> ParityModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Odd parity if `parity_enable` is set"]
    #[inline(always)]
    pub fn odd(self) -> &'a mut crate::W<REG> {
        self.variant(ParityMode::Odd)
    }
    #[doc = "Even parity if `parity_enable` is set"]
    #[inline(always)]
    pub fn even(self) -> &'a mut crate::W<REG> {
        self.variant(ParityMode::Even)
    }
}
#[doc = "Enable IR transmit mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IrTransmit {
    #[doc = "1: Enable IR transmit mode"]
    Enable = 1,
    #[doc = "0: Disable IR transmit mode"]
    Disable = 0,
}
impl From<IrTransmit> for bool {
    #[inline(always)]
    fn from(variant: IrTransmit) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ir_transmit` reader - Enable IR transmit mode"]
pub type IrTransmitR = crate::BitReader<IrTransmit>;
impl IrTransmitR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IrTransmit {
        match self.bits {
            true => IrTransmit::Enable,
            false => IrTransmit::Disable,
        }
    }
    #[doc = "Enable IR transmit mode"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == IrTransmit::Enable
    }
    #[doc = "Disable IR transmit mode"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == IrTransmit::Disable
    }
}
#[doc = "Field `ir_transmit` writer - Enable IR transmit mode"]
pub type IrTransmitW<'a, REG> = crate::BitWriter<'a, REG, IrTransmit>;
impl<'a, REG> IrTransmitW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable IR transmit mode"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(IrTransmit::Enable)
    }
    #[doc = "Disable IR transmit mode"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(IrTransmit::Disable)
    }
}
#[doc = "Inverse transmit signal output in IR mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IrInverse {
    #[doc = "1: Inverse transmit input in IR mode"]
    Inverse = 1,
    #[doc = "0: Don't inverse transmit input in IR mode"]
    NoInverse = 0,
}
impl From<IrInverse> for bool {
    #[inline(always)]
    fn from(variant: IrInverse) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ir_inverse` reader - Inverse transmit signal output in IR mode"]
pub type IrInverseR = crate::BitReader<IrInverse>;
impl IrInverseR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IrInverse {
        match self.bits {
            true => IrInverse::Inverse,
            false => IrInverse::NoInverse,
        }
    }
    #[doc = "Inverse transmit input in IR mode"]
    #[inline(always)]
    pub fn is_inverse(&self) -> bool {
        *self == IrInverse::Inverse
    }
    #[doc = "Don't inverse transmit input in IR mode"]
    #[inline(always)]
    pub fn is_no_inverse(&self) -> bool {
        *self == IrInverse::NoInverse
    }
}
#[doc = "Field `ir_inverse` writer - Inverse transmit signal output in IR mode"]
pub type IrInverseW<'a, REG> = crate::BitWriter<'a, REG, IrInverse>;
impl<'a, REG> IrInverseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Inverse transmit input in IR mode"]
    #[inline(always)]
    pub fn inverse(self) -> &'a mut crate::W<REG> {
        self.variant(IrInverse::Inverse)
    }
    #[doc = "Don't inverse transmit input in IR mode"]
    #[inline(always)]
    pub fn no_inverse(self) -> &'a mut crate::W<REG> {
        self.variant(IrInverse::NoInverse)
    }
}
#[doc = "Bit count for each transmit data word\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WordLength {
    #[doc = "4: Each word includes 5 bits"]
    Five = 4,
    #[doc = "5: Each word includes 6 bits"]
    Six = 5,
    #[doc = "6: Each word includes 7 bits"]
    Seven = 6,
    #[doc = "7: Each word includes 8 bits"]
    Eight = 7,
}
impl From<WordLength> for u8 {
    #[inline(always)]
    fn from(variant: WordLength) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WordLength {
    type Ux = u8;
}
impl crate::IsEnum for WordLength {}
#[doc = "Field `word_length` reader - Bit count for each transmit data word"]
pub type WordLengthR = crate::FieldReader<WordLength>;
impl WordLengthR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<WordLength> {
        match self.bits {
            4 => Some(WordLength::Five),
            5 => Some(WordLength::Six),
            6 => Some(WordLength::Seven),
            7 => Some(WordLength::Eight),
            _ => None,
        }
    }
    #[doc = "Each word includes 5 bits"]
    #[inline(always)]
    pub fn is_five(&self) -> bool {
        *self == WordLength::Five
    }
    #[doc = "Each word includes 6 bits"]
    #[inline(always)]
    pub fn is_six(&self) -> bool {
        *self == WordLength::Six
    }
    #[doc = "Each word includes 7 bits"]
    #[inline(always)]
    pub fn is_seven(&self) -> bool {
        *self == WordLength::Seven
    }
    #[doc = "Each word includes 8 bits"]
    #[inline(always)]
    pub fn is_eight(&self) -> bool {
        *self == WordLength::Eight
    }
}
#[doc = "Field `word_length` writer - Bit count for each transmit data word"]
pub type WordLengthW<'a, REG> = crate::FieldWriter<'a, REG, 3, WordLength>;
impl<'a, REG> WordLengthW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Each word includes 5 bits"]
    #[inline(always)]
    pub fn five(self) -> &'a mut crate::W<REG> {
        self.variant(WordLength::Five)
    }
    #[doc = "Each word includes 6 bits"]
    #[inline(always)]
    pub fn six(self) -> &'a mut crate::W<REG> {
        self.variant(WordLength::Six)
    }
    #[doc = "Each word includes 7 bits"]
    #[inline(always)]
    pub fn seven(self) -> &'a mut crate::W<REG> {
        self.variant(WordLength::Seven)
    }
    #[doc = "Each word includes 8 bits"]
    #[inline(always)]
    pub fn eight(self) -> &'a mut crate::W<REG> {
        self.variant(WordLength::Eight)
    }
}
#[doc = "Number of stop bits\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StopBits {
    #[doc = "0: 0.5 stop bits"]
    ZeroPFive = 0,
    #[doc = "1: 1 stop bit"]
    One = 1,
    #[doc = "2: 1.5 stop bits"]
    OnePFive = 2,
    #[doc = "3: 2 stop bits"]
    Two = 3,
}
impl From<StopBits> for u8 {
    #[inline(always)]
    fn from(variant: StopBits) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for StopBits {
    type Ux = u8;
}
impl crate::IsEnum for StopBits {}
#[doc = "Field `stop_bits` reader - Number of stop bits"]
pub type StopBitsR = crate::FieldReader<StopBits>;
impl StopBitsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> StopBits {
        match self.bits {
            0 => StopBits::ZeroPFive,
            1 => StopBits::One,
            2 => StopBits::OnePFive,
            3 => StopBits::Two,
            _ => unreachable!(),
        }
    }
    #[doc = "0.5 stop bits"]
    #[inline(always)]
    pub fn is_zero_p_five(&self) -> bool {
        *self == StopBits::ZeroPFive
    }
    #[doc = "1 stop bit"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == StopBits::One
    }
    #[doc = "1.5 stop bits"]
    #[inline(always)]
    pub fn is_one_p_five(&self) -> bool {
        *self == StopBits::OnePFive
    }
    #[doc = "2 stop bits"]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == StopBits::Two
    }
}
#[doc = "Field `stop_bits` writer - Number of stop bits"]
pub type StopBitsW<'a, REG> = crate::FieldWriter<'a, REG, 2, StopBits, crate::Safe>;
impl<'a, REG> StopBitsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0.5 stop bits"]
    #[inline(always)]
    pub fn zero_p_five(self) -> &'a mut crate::W<REG> {
        self.variant(StopBits::ZeroPFive)
    }
    #[doc = "1 stop bit"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(StopBits::One)
    }
    #[doc = "1.5 stop bits"]
    #[inline(always)]
    pub fn one_p_five(self) -> &'a mut crate::W<REG> {
        self.variant(StopBits::OnePFive)
    }
    #[doc = "2 stop bits"]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(StopBits::Two)
    }
}
#[doc = "Field `break_bits` reader - Number of break bits for LIN protocol"]
pub type BreakBitsR = crate::FieldReader;
#[doc = "Field `break_bits` writer - Number of break bits for LIN protocol"]
pub type BreakBitsW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `transfer_length` reader - Length of words per UART transmit transfer\n\n This field is ignored when `freerun` mode is enabled."]
pub type TransferLengthR = crate::FieldReader<u16>;
#[doc = "Field `transfer_length` writer - Length of words per UART transmit transfer\n\n This field is ignored when `freerun` mode is enabled."]
pub type TransferLengthW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bit 0 - Enable transmit function"]
    #[inline(always)]
    pub fn function(&self) -> FunctionR {
        FunctionR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable Clear-to-Send flow control signal"]
    #[inline(always)]
    pub fn cts(&self) -> CtsR {
        CtsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable freerun mode"]
    #[inline(always)]
    pub fn freerun(&self) -> FreerunR {
        FreerunR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Local Interconnect Network protocol enable"]
    #[inline(always)]
    pub fn lin_transmit(&self) -> LinTransmitR {
        LinTransmitR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Enable transmit parity check"]
    #[inline(always)]
    pub fn parity_enable(&self) -> ParityEnableR {
        ParityEnableR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Select transmit parity mode if enabled"]
    #[inline(always)]
    pub fn parity_mode(&self) -> ParityModeR {
        ParityModeR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Enable IR transmit mode"]
    #[inline(always)]
    pub fn ir_transmit(&self) -> IrTransmitR {
        IrTransmitR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Inverse transmit signal output in IR mode"]
    #[inline(always)]
    pub fn ir_inverse(&self) -> IrInverseR {
        IrInverseR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Bit count for each transmit data word"]
    #[inline(always)]
    pub fn word_length(&self) -> WordLengthR {
        WordLengthR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:12 - Number of stop bits"]
    #[inline(always)]
    pub fn stop_bits(&self) -> StopBitsR {
        StopBitsR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:15 - Number of break bits for LIN protocol"]
    #[inline(always)]
    pub fn break_bits(&self) -> BreakBitsR {
        BreakBitsR::new(((self.bits >> 13) & 7) as u8)
    }
    #[doc = "Bits 16:31 - Length of words per UART transmit transfer\n\n This field is ignored when `freerun` mode is enabled."]
    #[inline(always)]
    pub fn transfer_length(&self) -> TransferLengthR {
        TransferLengthR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - Enable transmit function"]
    #[inline(always)]
    pub fn function(&mut self) -> FunctionW<'_, TransmitConfigSpec> {
        FunctionW::new(self, 0)
    }
    #[doc = "Bit 1 - Enable Clear-to-Send flow control signal"]
    #[inline(always)]
    pub fn cts(&mut self) -> CtsW<'_, TransmitConfigSpec> {
        CtsW::new(self, 1)
    }
    #[doc = "Bit 2 - Enable freerun mode"]
    #[inline(always)]
    pub fn freerun(&mut self) -> FreerunW<'_, TransmitConfigSpec> {
        FreerunW::new(self, 2)
    }
    #[doc = "Bit 3 - Local Interconnect Network protocol enable"]
    #[inline(always)]
    pub fn lin_transmit(&mut self) -> LinTransmitW<'_, TransmitConfigSpec> {
        LinTransmitW::new(self, 3)
    }
    #[doc = "Bit 4 - Enable transmit parity check"]
    #[inline(always)]
    pub fn parity_enable(&mut self) -> ParityEnableW<'_, TransmitConfigSpec> {
        ParityEnableW::new(self, 4)
    }
    #[doc = "Bit 5 - Select transmit parity mode if enabled"]
    #[inline(always)]
    pub fn parity_mode(&mut self) -> ParityModeW<'_, TransmitConfigSpec> {
        ParityModeW::new(self, 5)
    }
    #[doc = "Bit 6 - Enable IR transmit mode"]
    #[inline(always)]
    pub fn ir_transmit(&mut self) -> IrTransmitW<'_, TransmitConfigSpec> {
        IrTransmitW::new(self, 6)
    }
    #[doc = "Bit 7 - Inverse transmit signal output in IR mode"]
    #[inline(always)]
    pub fn ir_inverse(&mut self) -> IrInverseW<'_, TransmitConfigSpec> {
        IrInverseW::new(self, 7)
    }
    #[doc = "Bits 8:10 - Bit count for each transmit data word"]
    #[inline(always)]
    pub fn word_length(&mut self) -> WordLengthW<'_, TransmitConfigSpec> {
        WordLengthW::new(self, 8)
    }
    #[doc = "Bits 11:12 - Number of stop bits"]
    #[inline(always)]
    pub fn stop_bits(&mut self) -> StopBitsW<'_, TransmitConfigSpec> {
        StopBitsW::new(self, 11)
    }
    #[doc = "Bits 13:15 - Number of break bits for LIN protocol"]
    #[inline(always)]
    pub fn break_bits(&mut self) -> BreakBitsW<'_, TransmitConfigSpec> {
        BreakBitsW::new(self, 13)
    }
    #[doc = "Bits 16:31 - Length of words per UART transmit transfer\n\n This field is ignored when `freerun` mode is enabled."]
    #[inline(always)]
    pub fn transfer_length(&mut self) -> TransferLengthW<'_, TransmitConfigSpec> {
        TransferLengthW::new(self, 16)
    }
}
#[doc = "Transmit configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`transmit_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`transmit_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TransmitConfigSpec;
impl crate::RegisterSpec for TransmitConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`transmit_config::R`](R) reader structure"]
impl crate::Readable for TransmitConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`transmit_config::W`](W) writer structure"]
impl crate::Writable for TransmitConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets transmit_config to value 0x8f00"]
impl crate::Resettable for TransmitConfigSpec {
    const RESET_VALUE: u32 = 0x8f00;
}
