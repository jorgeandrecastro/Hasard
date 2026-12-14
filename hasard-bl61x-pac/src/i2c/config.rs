#[doc = "Register `config` reader"]
pub type R = crate::R<ConfigSpec>;
#[doc = "Register `config` writer"]
pub type W = crate::W<ConfigSpec>;
#[doc = "Enable signal of I2C master function\n\n Asserting this bit will trigger the transaction, and should be de-asserted after finish.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasterEnable {
    #[doc = "1: Enable I2C master function"]
    Enable = 1,
    #[doc = "0: Disable I2C master function"]
    Disable = 0,
}
impl From<MasterEnable> for bool {
    #[inline(always)]
    fn from(variant: MasterEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `master_enable` reader - Enable signal of I2C master function\n\n Asserting this bit will trigger the transaction, and should be de-asserted after finish."]
pub type MasterEnableR = crate::BitReader<MasterEnable>;
impl MasterEnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MasterEnable {
        match self.bits {
            true => MasterEnable::Enable,
            false => MasterEnable::Disable,
        }
    }
    #[doc = "Enable I2C master function"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == MasterEnable::Enable
    }
    #[doc = "Disable I2C master function"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == MasterEnable::Disable
    }
}
#[doc = "Field `master_enable` writer - Enable signal of I2C master function\n\n Asserting this bit will trigger the transaction, and should be de-asserted after finish."]
pub type MasterEnableW<'a, REG> = crate::BitWriter<'a, REG, MasterEnable>;
impl<'a, REG> MasterEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable I2C master function"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(MasterEnable::Enable)
    }
    #[doc = "Disable I2C master function"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(MasterEnable::Disable)
    }
}
#[doc = "Packet transfer direction\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferDirection {
    #[doc = "0: Write from master side"]
    Write = 0,
    #[doc = "1: Read from master side"]
    Read = 1,
}
impl From<TransferDirection> for bool {
    #[inline(always)]
    fn from(variant: TransferDirection) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `transfer_direction` reader - Packet transfer direction"]
pub type TransferDirectionR = crate::BitReader<TransferDirection>;
impl TransferDirectionR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TransferDirection {
        match self.bits {
            false => TransferDirection::Write,
            true => TransferDirection::Read,
        }
    }
    #[doc = "Write from master side"]
    #[inline(always)]
    pub fn is_write(&self) -> bool {
        *self == TransferDirection::Write
    }
    #[doc = "Read from master side"]
    #[inline(always)]
    pub fn is_read(&self) -> bool {
        *self == TransferDirection::Read
    }
}
#[doc = "Field `transfer_direction` writer - Packet transfer direction"]
pub type TransferDirectionW<'a, REG> = crate::BitWriter<'a, REG, TransferDirection>;
impl<'a, REG> TransferDirectionW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Write from master side"]
    #[inline(always)]
    pub fn write(self) -> &'a mut crate::W<REG> {
        self.variant(TransferDirection::Write)
    }
    #[doc = "Read from master side"]
    #[inline(always)]
    pub fn read(self) -> &'a mut crate::W<REG> {
        self.variant(TransferDirection::Read)
    }
}
#[doc = "Enable de-glitch function on all input pins\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeglitchEnable {
    #[doc = "1: Enable de-glitch function on inputs"]
    Enable = 1,
    #[doc = "0: Disable de-glitch function on inputs"]
    Disable = 0,
}
impl From<DeglitchEnable> for bool {
    #[inline(always)]
    fn from(variant: DeglitchEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `deglitch_enable` reader - Enable de-glitch function on all input pins"]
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
    #[doc = "Enable de-glitch function on inputs"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DeglitchEnable::Enable
    }
    #[doc = "Disable de-glitch function on inputs"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DeglitchEnable::Disable
    }
}
#[doc = "Field `deglitch_enable` writer - Enable de-glitch function on all input pins"]
pub type DeglitchEnableW<'a, REG> = crate::BitWriter<'a, REG, DeglitchEnable>;
impl<'a, REG> DeglitchEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable de-glitch function on inputs"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(DeglitchEnable::Enable)
    }
    #[doc = "Disable de-glitch function on inputs"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(DeglitchEnable::Disable)
    }
}
#[doc = "Enable I2C clock synchronization\n\n Enable this bit to support multi-master and clock-stretching. It should not be turned-off normally.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSynchronize {
    #[doc = "1: Enable clock synchronization"]
    Enable = 1,
    #[doc = "0: Disable clock synchronization"]
    Disable = 0,
}
impl From<ClockSynchronize> for bool {
    #[inline(always)]
    fn from(variant: ClockSynchronize) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `clock_synchronize` reader - Enable I2C clock synchronization\n\n Enable this bit to support multi-master and clock-stretching. It should not be turned-off normally."]
pub type ClockSynchronizeR = crate::BitReader<ClockSynchronize>;
impl ClockSynchronizeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ClockSynchronize {
        match self.bits {
            true => ClockSynchronize::Enable,
            false => ClockSynchronize::Disable,
        }
    }
    #[doc = "Enable clock synchronization"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == ClockSynchronize::Enable
    }
    #[doc = "Disable clock synchronization"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == ClockSynchronize::Disable
    }
}
#[doc = "Field `clock_synchronize` writer - Enable I2C clock synchronization\n\n Enable this bit to support multi-master and clock-stretching. It should not be turned-off normally."]
pub type ClockSynchronizeW<'a, REG> = crate::BitWriter<'a, REG, ClockSynchronize>;
impl<'a, REG> ClockSynchronizeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable clock synchronization"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(ClockSynchronize::Enable)
    }
    #[doc = "Disable clock synchronization"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(ClockSynchronize::Disable)
    }
}
#[doc = "Enable sub-address fields\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubAddressEnable {
    #[doc = "1: Enable sub-address fields"]
    Enable = 1,
    #[doc = "0: Disable sub-address fields"]
    Disable = 0,
}
impl From<SubAddressEnable> for bool {
    #[inline(always)]
    fn from(variant: SubAddressEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `sub_address_enable` reader - Enable sub-address fields"]
pub type SubAddressEnableR = crate::BitReader<SubAddressEnable>;
impl SubAddressEnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SubAddressEnable {
        match self.bits {
            true => SubAddressEnable::Enable,
            false => SubAddressEnable::Disable,
        }
    }
    #[doc = "Enable sub-address fields"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == SubAddressEnable::Enable
    }
    #[doc = "Disable sub-address fields"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == SubAddressEnable::Disable
    }
}
#[doc = "Field `sub_address_enable` writer - Enable sub-address fields"]
pub type SubAddressEnableW<'a, REG> = crate::BitWriter<'a, REG, SubAddressEnable>;
impl<'a, REG> SubAddressEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable sub-address fields"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(SubAddressEnable::Enable)
    }
    #[doc = "Disable sub-address fields"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(SubAddressEnable::Disable)
    }
}
#[doc = "Byte count for I2C sub-address\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SubAddressLength {
    #[doc = "0: Sub-addresses include 1 byte"]
    One = 0,
    #[doc = "1: Sub-addresses include 2 bytes"]
    Two = 1,
    #[doc = "2: Sub-addresses include 3 bytes"]
    Three = 2,
    #[doc = "3: Sub-addresses include 4 bytes"]
    Four = 3,
}
impl From<SubAddressLength> for u8 {
    #[inline(always)]
    fn from(variant: SubAddressLength) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for SubAddressLength {
    type Ux = u8;
}
impl crate::IsEnum for SubAddressLength {}
#[doc = "Field `sub_address_length` reader - Byte count for I2C sub-address"]
pub type SubAddressLengthR = crate::FieldReader<SubAddressLength>;
impl SubAddressLengthR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SubAddressLength {
        match self.bits {
            0 => SubAddressLength::One,
            1 => SubAddressLength::Two,
            2 => SubAddressLength::Three,
            3 => SubAddressLength::Four,
            _ => unreachable!(),
        }
    }
    #[doc = "Sub-addresses include 1 byte"]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == SubAddressLength::One
    }
    #[doc = "Sub-addresses include 2 bytes"]
    #[inline(always)]
    pub fn is_two(&self) -> bool {
        *self == SubAddressLength::Two
    }
    #[doc = "Sub-addresses include 3 bytes"]
    #[inline(always)]
    pub fn is_three(&self) -> bool {
        *self == SubAddressLength::Three
    }
    #[doc = "Sub-addresses include 4 bytes"]
    #[inline(always)]
    pub fn is_four(&self) -> bool {
        *self == SubAddressLength::Four
    }
}
#[doc = "Field `sub_address_length` writer - Byte count for I2C sub-address"]
pub type SubAddressLengthW<'a, REG> = crate::FieldWriter<'a, REG, 2, SubAddressLength, crate::Safe>;
impl<'a, REG> SubAddressLengthW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Sub-addresses include 1 byte"]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(SubAddressLength::One)
    }
    #[doc = "Sub-addresses include 2 bytes"]
    #[inline(always)]
    pub fn two(self) -> &'a mut crate::W<REG> {
        self.variant(SubAddressLength::Two)
    }
    #[doc = "Sub-addresses include 3 bytes"]
    #[inline(always)]
    pub fn three(self) -> &'a mut crate::W<REG> {
        self.variant(SubAddressLength::Three)
    }
    #[doc = "Sub-addresses include 4 bytes"]
    #[inline(always)]
    pub fn four(self) -> &'a mut crate::W<REG> {
        self.variant(SubAddressLength::Four)
    }
}
#[doc = "Field `i2c_cr_i2c_10b_addr_en` reader - "]
pub type I2cCrI2c10bAddrEnR = crate::BitReader;
#[doc = "Field `i2c_cr_i2c_10b_addr_en` writer - "]
pub type I2cCrI2c10bAddrEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `slave_address` reader - I2C transaction slave address"]
pub type SlaveAddressR = crate::FieldReader<u16>;
#[doc = "Field `slave_address` writer - I2C transaction slave address"]
pub type SlaveAddressW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `packet_length` reader - Byte count for each packet"]
pub type PacketLengthR = crate::FieldReader;
#[doc = "Field `packet_length` writer - Byte count for each packet"]
pub type PacketLengthW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `deglitch_cycle` reader - De-glitch function cycle count"]
pub type DeglitchCycleR = crate::FieldReader;
#[doc = "Field `deglitch_cycle` writer - De-glitch function cycle count"]
pub type DeglitchCycleW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 0 - Enable signal of I2C master function\n\n Asserting this bit will trigger the transaction, and should be de-asserted after finish."]
    #[inline(always)]
    pub fn master_enable(&self) -> MasterEnableR {
        MasterEnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Packet transfer direction"]
    #[inline(always)]
    pub fn transfer_direction(&self) -> TransferDirectionR {
        TransferDirectionR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Enable de-glitch function on all input pins"]
    #[inline(always)]
    pub fn deglitch_enable(&self) -> DeglitchEnableR {
        DeglitchEnableR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Enable I2C clock synchronization\n\n Enable this bit to support multi-master and clock-stretching. It should not be turned-off normally."]
    #[inline(always)]
    pub fn clock_synchronize(&self) -> ClockSynchronizeR {
        ClockSynchronizeR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Enable sub-address fields"]
    #[inline(always)]
    pub fn sub_address_enable(&self) -> SubAddressEnableR {
        SubAddressEnableR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Byte count for I2C sub-address"]
    #[inline(always)]
    pub fn sub_address_length(&self) -> SubAddressLengthR {
        SubAddressLengthR::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn i2c_cr_i2c_10b_addr_en(&self) -> I2cCrI2c10bAddrEnR {
        I2cCrI2c10bAddrEnR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:17 - I2C transaction slave address"]
    #[inline(always)]
    pub fn slave_address(&self) -> SlaveAddressR {
        SlaveAddressR::new(((self.bits >> 8) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:27 - Byte count for each packet"]
    #[inline(always)]
    pub fn packet_length(&self) -> PacketLengthR {
        PacketLengthR::new(((self.bits >> 20) & 0xff) as u8)
    }
    #[doc = "Bits 28:31 - De-glitch function cycle count"]
    #[inline(always)]
    pub fn deglitch_cycle(&self) -> DeglitchCycleR {
        DeglitchCycleR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Enable signal of I2C master function\n\n Asserting this bit will trigger the transaction, and should be de-asserted after finish."]
    #[inline(always)]
    pub fn master_enable(&mut self) -> MasterEnableW<'_, ConfigSpec> {
        MasterEnableW::new(self, 0)
    }
    #[doc = "Bit 1 - Packet transfer direction"]
    #[inline(always)]
    pub fn transfer_direction(&mut self) -> TransferDirectionW<'_, ConfigSpec> {
        TransferDirectionW::new(self, 1)
    }
    #[doc = "Bit 2 - Enable de-glitch function on all input pins"]
    #[inline(always)]
    pub fn deglitch_enable(&mut self) -> DeglitchEnableW<'_, ConfigSpec> {
        DeglitchEnableW::new(self, 2)
    }
    #[doc = "Bit 3 - Enable I2C clock synchronization\n\n Enable this bit to support multi-master and clock-stretching. It should not be turned-off normally."]
    #[inline(always)]
    pub fn clock_synchronize(&mut self) -> ClockSynchronizeW<'_, ConfigSpec> {
        ClockSynchronizeW::new(self, 3)
    }
    #[doc = "Bit 4 - Enable sub-address fields"]
    #[inline(always)]
    pub fn sub_address_enable(&mut self) -> SubAddressEnableW<'_, ConfigSpec> {
        SubAddressEnableW::new(self, 4)
    }
    #[doc = "Bits 5:6 - Byte count for I2C sub-address"]
    #[inline(always)]
    pub fn sub_address_length(&mut self) -> SubAddressLengthW<'_, ConfigSpec> {
        SubAddressLengthW::new(self, 5)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn i2c_cr_i2c_10b_addr_en(&mut self) -> I2cCrI2c10bAddrEnW<'_, ConfigSpec> {
        I2cCrI2c10bAddrEnW::new(self, 7)
    }
    #[doc = "Bits 8:17 - I2C transaction slave address"]
    #[inline(always)]
    pub fn slave_address(&mut self) -> SlaveAddressW<'_, ConfigSpec> {
        SlaveAddressW::new(self, 8)
    }
    #[doc = "Bits 20:27 - Byte count for each packet"]
    #[inline(always)]
    pub fn packet_length(&mut self) -> PacketLengthW<'_, ConfigSpec> {
        PacketLengthW::new(self, 20)
    }
    #[doc = "Bits 28:31 - De-glitch function cycle count"]
    #[inline(always)]
    pub fn deglitch_cycle(&mut self) -> DeglitchCycleW<'_, ConfigSpec> {
        DeglitchCycleW::new(self, 28)
    }
}
#[doc = "Function configuration register\n\nYou can [`read`](crate::Reg::read) this register and get [`config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ConfigSpec;
impl crate::RegisterSpec for ConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`config::R`](R) reader structure"]
impl crate::Readable for ConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`config::W`](W) writer structure"]
impl crate::Writable for ConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets config to value 0x0a"]
impl crate::Resettable for ConfigSpec {
    const RESET_VALUE: u32 = 0x0a;
}
