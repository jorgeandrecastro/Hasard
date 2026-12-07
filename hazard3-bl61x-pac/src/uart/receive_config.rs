#[doc = "Register `receive_config` reader"]
pub type R = crate::R<ReceiveConfigSpec>;
#[doc = "Register `receive_config` writer"]
pub type W = crate::W<ReceiveConfigSpec>;
#[doc = "Enable receive function\n\nValue on reset: 0"]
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
#[doc = "Field `function` reader - Enable receive function"]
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
#[doc = "Field `function` writer - Enable receive function"]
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
#[doc = "Enable receive auto baudrate detection\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoBaudrate {
    #[doc = "1: Enable auto baudrate upon receive"]
    Enable = 1,
    #[doc = "0: Disable auto baudrate upon receive"]
    Disable = 0,
}
impl From<AutoBaudrate> for bool {
    #[inline(always)]
    fn from(variant: AutoBaudrate) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `auto_baudrate` reader - Enable receive auto baudrate detection"]
pub type AutoBaudrateR = crate::BitReader<AutoBaudrate>;
impl AutoBaudrateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> AutoBaudrate {
        match self.bits {
            true => AutoBaudrate::Enable,
            false => AutoBaudrate::Disable,
        }
    }
    #[doc = "Enable auto baudrate upon receive"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == AutoBaudrate::Enable
    }
    #[doc = "Disable auto baudrate upon receive"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == AutoBaudrate::Disable
    }
}
#[doc = "Field `auto_baudrate` writer - Enable receive auto baudrate detection"]
pub type AutoBaudrateW<'a, REG> = crate::BitWriter<'a, REG, AutoBaudrate>;
impl<'a, REG> AutoBaudrateW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable auto baudrate upon receive"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(AutoBaudrate::Enable)
    }
    #[doc = "Disable auto baudrate upon receive"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(AutoBaudrate::Disable)
    }
}
#[doc = "Local Interconnect Network protocol enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinReceive {
    #[doc = "1: Enable Local Interconnect Network protocol"]
    Enable = 1,
    #[doc = "0: Disable Local Interconnect Network protocol"]
    Disable = 0,
}
impl From<LinReceive> for bool {
    #[inline(always)]
    fn from(variant: LinReceive) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `lin_receive` reader - Local Interconnect Network protocol enable"]
pub type LinReceiveR = crate::BitReader<LinReceive>;
impl LinReceiveR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> LinReceive {
        match self.bits {
            true => LinReceive::Enable,
            false => LinReceive::Disable,
        }
    }
    #[doc = "Enable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == LinReceive::Enable
    }
    #[doc = "Disable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == LinReceive::Disable
    }
}
#[doc = "Field `lin_receive` writer - Local Interconnect Network protocol enable"]
pub type LinReceiveW<'a, REG> = crate::BitWriter<'a, REG, LinReceive>;
impl<'a, REG> LinReceiveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(LinReceive::Enable)
    }
    #[doc = "Disable Local Interconnect Network protocol"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(LinReceive::Disable)
    }
}
#[doc = "Enable receive parity check\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParityEnable {
    #[doc = "1: Enable receive parity check"]
    Enable = 1,
    #[doc = "0: Disable receive parity check"]
    Disable = 0,
}
impl From<ParityEnable> for bool {
    #[inline(always)]
    fn from(variant: ParityEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `parity_enable` reader - Enable receive parity check"]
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
    #[doc = "Enable receive parity check"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == ParityEnable::Enable
    }
    #[doc = "Disable receive parity check"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == ParityEnable::Disable
    }
}
#[doc = "Field `parity_enable` writer - Enable receive parity check"]
pub type ParityEnableW<'a, REG> = crate::BitWriter<'a, REG, ParityEnable>;
impl<'a, REG> ParityEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable receive parity check"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(ParityEnable::Enable)
    }
    #[doc = "Disable receive parity check"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(ParityEnable::Disable)
    }
}
#[doc = "Select receive parity mode if enabled\n\nValue on reset: 0"]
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
#[doc = "Field `parity_mode` reader - Select receive parity mode if enabled"]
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
#[doc = "Field `parity_mode` writer - Select receive parity mode if enabled"]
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
#[doc = "Enable IR receive mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IrReceive {
    #[doc = "1: Enable IR receive mode"]
    Enable = 1,
    #[doc = "0: Disable IR receive mode"]
    Disable = 0,
}
impl From<IrReceive> for bool {
    #[inline(always)]
    fn from(variant: IrReceive) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ir_receive` reader - Enable IR receive mode"]
pub type IrReceiveR = crate::BitReader<IrReceive>;
impl IrReceiveR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IrReceive {
        match self.bits {
            true => IrReceive::Enable,
            false => IrReceive::Disable,
        }
    }
    #[doc = "Enable IR receive mode"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == IrReceive::Enable
    }
    #[doc = "Disable IR receive mode"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == IrReceive::Disable
    }
}
#[doc = "Field `ir_receive` writer - Enable IR receive mode"]
pub type IrReceiveW<'a, REG> = crate::BitWriter<'a, REG, IrReceive>;
impl<'a, REG> IrReceiveW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable IR receive mode"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(IrReceive::Enable)
    }
    #[doc = "Disable IR receive mode"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(IrReceive::Disable)
    }
}
#[doc = "Inverse receive signal output in IR mode\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IrInverse {
    #[doc = "1: Inverse receive input in IR mode"]
    Inverse = 1,
    #[doc = "0: Don't inverse receive input in IR mode"]
    NoInverse = 0,
}
impl From<IrInverse> for bool {
    #[inline(always)]
    fn from(variant: IrInverse) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ir_inverse` reader - Inverse receive signal output in IR mode"]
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
    #[doc = "Inverse receive input in IR mode"]
    #[inline(always)]
    pub fn is_inverse(&self) -> bool {
        *self == IrInverse::Inverse
    }
    #[doc = "Don't inverse receive input in IR mode"]
    #[inline(always)]
    pub fn is_no_inverse(&self) -> bool {
        *self == IrInverse::NoInverse
    }
}
#[doc = "Field `ir_inverse` writer - Inverse receive signal output in IR mode"]
pub type IrInverseW<'a, REG> = crate::BitWriter<'a, REG, IrInverse>;
impl<'a, REG> IrInverseW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Inverse receive input in IR mode"]
    #[inline(always)]
    pub fn inverse(self) -> &'a mut crate::W<REG> {
        self.variant(IrInverse::Inverse)
    }
    #[doc = "Don't inverse receive input in IR mode"]
    #[inline(always)]
    pub fn no_inverse(self) -> &'a mut crate::W<REG> {
        self.variant(IrInverse::NoInverse)
    }
}
#[doc = "Bit count for each receive data word\n\nValue on reset: 7"]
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
#[doc = "Field `word_length` reader - Bit count for each receive data word"]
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
#[doc = "Field `word_length` writer - Bit count for each receive data word"]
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
#[doc = "Enable receive de-glitch function\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeglitchEnable {
    #[doc = "1: Enable de-glitch function upon receive"]
    Enable = 1,
    #[doc = "0: Disable de-glitch function upon receive"]
    Disable = 0,
}
impl From<DeglitchEnable> for bool {
    #[inline(always)]
    fn from(variant: DeglitchEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `deglitch_enable` reader - Enable receive de-glitch function"]
pub type DeglitchEnableR = crate::BitReader<DeglitchEnable>;
impl DeglitchEnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DeglitchEnable {
        match self.bits {
            true => DeglitchEnable::Enable,
            false => DeglitchEnable::Disable,
        }
    }
    #[doc = "Enable de-glitch function upon receive"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DeglitchEnable::Enable
    }
    #[doc = "Disable de-glitch function upon receive"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DeglitchEnable::Disable
    }
}
#[doc = "Field `deglitch_enable` writer - Enable receive de-glitch function"]
pub type DeglitchEnableW<'a, REG> = crate::BitWriter<'a, REG, DeglitchEnable>;
impl<'a, REG> DeglitchEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable de-glitch function upon receive"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(DeglitchEnable::Enable)
    }
    #[doc = "Disable de-glitch function upon receive"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(DeglitchEnable::Disable)
    }
}
#[doc = "Field `deglitch_cycle` reader - De-glitch function cycle count"]
pub type DeglitchCycleR = crate::FieldReader;
#[doc = "Field `deglitch_cycle` writer - De-glitch function cycle count"]
pub type DeglitchCycleW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `transfer_length` reader - Length of words per UART receive transfer"]
pub type TransferLengthR = crate::FieldReader<u16>;
#[doc = "Field `transfer_length` writer - Length of words per UART receive transfer"]
pub type TransferLengthW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bit 0 - Enable receive function"]
    #[inline(always)]
    pub fn function(&self) -> FunctionR {
        FunctionR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable receive auto baudrate detection"]
    #[inline(always)]
    pub fn auto_baudrate(&self) -> AutoBaudrateR {
        AutoBaudrateR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - Local Interconnect Network protocol enable"]
    #[inline(always)]
    pub fn lin_receive(&self) -> LinReceiveR {
        LinReceiveR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Enable receive parity check"]
    #[inline(always)]
    pub fn parity_enable(&self) -> ParityEnableR {
        ParityEnableR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Select receive parity mode if enabled"]
    #[inline(always)]
    pub fn parity_mode(&self) -> ParityModeR {
        ParityModeR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Enable IR receive mode"]
    #[inline(always)]
    pub fn ir_receive(&self) -> IrReceiveR {
        IrReceiveR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Inverse receive signal output in IR mode"]
    #[inline(always)]
    pub fn ir_inverse(&self) -> IrInverseR {
        IrInverseR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Bit count for each receive data word"]
    #[inline(always)]
    pub fn word_length(&self) -> WordLengthR {
        WordLengthR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bit 11 - Enable receive de-glitch function"]
    #[inline(always)]
    pub fn deglitch_enable(&self) -> DeglitchEnableR {
        DeglitchEnableR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:15 - De-glitch function cycle count"]
    #[inline(always)]
    pub fn deglitch_cycle(&self) -> DeglitchCycleR {
        DeglitchCycleR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Length of words per UART receive transfer"]
    #[inline(always)]
    pub fn transfer_length(&self) -> TransferLengthR {
        TransferLengthR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bit 0 - Enable receive function"]
    #[inline(always)]
    pub fn function(&mut self) -> FunctionW<'_, ReceiveConfigSpec> {
        FunctionW::new(self, 0)
    }
    #[doc = "Bit 1 - Enable receive auto baudrate detection"]
    #[inline(always)]
    pub fn auto_baudrate(&mut self) -> AutoBaudrateW<'_, ReceiveConfigSpec> {
        AutoBaudrateW::new(self, 1)
    }
    #[doc = "Bit 3 - Local Interconnect Network protocol enable"]
    #[inline(always)]
    pub fn lin_receive(&mut self) -> LinReceiveW<'_, ReceiveConfigSpec> {
        LinReceiveW::new(self, 3)
    }
    #[doc = "Bit 4 - Enable receive parity check"]
    #[inline(always)]
    pub fn parity_enable(&mut self) -> ParityEnableW<'_, ReceiveConfigSpec> {
        ParityEnableW::new(self, 4)
    }
    #[doc = "Bit 5 - Select receive parity mode if enabled"]
    #[inline(always)]
    pub fn parity_mode(&mut self) -> ParityModeW<'_, ReceiveConfigSpec> {
        ParityModeW::new(self, 5)
    }
    #[doc = "Bit 6 - Enable IR receive mode"]
    #[inline(always)]
    pub fn ir_receive(&mut self) -> IrReceiveW<'_, ReceiveConfigSpec> {
        IrReceiveW::new(self, 6)
    }
    #[doc = "Bit 7 - Inverse receive signal output in IR mode"]
    #[inline(always)]
    pub fn ir_inverse(&mut self) -> IrInverseW<'_, ReceiveConfigSpec> {
        IrInverseW::new(self, 7)
    }
    #[doc = "Bits 8:10 - Bit count for each receive data word"]
    #[inline(always)]
    pub fn word_length(&mut self) -> WordLengthW<'_, ReceiveConfigSpec> {
        WordLengthW::new(self, 8)
    }
    #[doc = "Bit 11 - Enable receive de-glitch function"]
    #[inline(always)]
    pub fn deglitch_enable(&mut self) -> DeglitchEnableW<'_, ReceiveConfigSpec> {
        DeglitchEnableW::new(self, 11)
    }
    #[doc = "Bits 12:15 - De-glitch function cycle count"]
    #[inline(always)]
    pub fn deglitch_cycle(&mut self) -> DeglitchCycleW<'_, ReceiveConfigSpec> {
        DeglitchCycleW::new(self, 12)
    }
    #[doc = "Bits 16:31 - Length of words per UART receive transfer"]
    #[inline(always)]
    pub fn transfer_length(&mut self) -> TransferLengthW<'_, ReceiveConfigSpec> {
        TransferLengthW::new(self, 16)
    }
}
#[doc = "Receive configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`receive_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`receive_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ReceiveConfigSpec;
impl crate::RegisterSpec for ReceiveConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`receive_config::R`](R) reader structure"]
impl crate::Readable for ReceiveConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`receive_config::W`](W) writer structure"]
impl crate::Writable for ReceiveConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets receive_config to value 0x0700"]
impl crate::Resettable for ReceiveConfigSpec {
    const RESET_VALUE: u32 = 0x0700;
}
