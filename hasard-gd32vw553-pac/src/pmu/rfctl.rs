#[doc = "Register `rfctl` reader"]
pub type R = crate::R<RfctlSpec>;
#[doc = "Register `rfctl` writer"]
pub type W = crate::W<RfctlSpec>;
#[doc = "Field `rfswen` reader - < RF software sequence enable"]
pub type RfswenR = crate::BitReader;
#[doc = "Field `rfswen` writer - < RF software sequence enable"]
pub type RfswenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rffs` reader - < software force start, open RF power"]
pub type RffsR = crate::BitReader;
#[doc = "Field `rffs` writer - < software force start, open RF power"]
pub type RffsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rffc` reader - < software force close, close RF power"]
pub type RffcR = crate::BitReader;
#[doc = "Field `rffc` writer - < software force close, close RF power"]
pub type RffcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mcu_pllup` reader - < software force open, open MCU PLL power"]
pub type McuPllupR = crate::BitReader;
#[doc = "Field `mcu_pllup` writer - < software force open, open MCU PLL power"]
pub type McuPllupW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mcu_plldown` reader - < software force close, close MCU PLL power"]
pub type McuPlldownR = crate::BitReader;
#[doc = "Field `mcu_plldown` writer - < software force close, close MCU PLL power"]
pub type McuPlldownW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `bleswen` reader - < BLE software sequence enable"]
pub type BleswenR = crate::BitReader;
#[doc = "Field `bleswen` writer - < BLE software sequence enable"]
pub type BleswenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rf_state` reader - < RF state"]
pub type RfStateR = crate::FieldReader;
#[doc = "Field `rf_state` writer - < RF state"]
pub type RfStateW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `mcu_state` reader - < MCU state"]
pub type McuStateR = crate::FieldReader;
#[doc = "Field `mcu_state` writer - < MCU state"]
pub type McuStateW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bit 0 - < RF software sequence enable"]
    #[inline(always)]
    pub fn rfswen(&self) -> RfswenR {
        RfswenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < software force start, open RF power"]
    #[inline(always)]
    pub fn rffs(&self) -> RffsR {
        RffsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < software force close, close RF power"]
    #[inline(always)]
    pub fn rffc(&self) -> RffcR {
        RffcR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < software force open, open MCU PLL power"]
    #[inline(always)]
    pub fn mcu_pllup(&self) -> McuPllupR {
        McuPllupR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < software force close, close MCU PLL power"]
    #[inline(always)]
    pub fn mcu_plldown(&self) -> McuPlldownR {
        McuPlldownR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < BLE software sequence enable"]
    #[inline(always)]
    pub fn bleswen(&self) -> BleswenR {
        BleswenR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 16:19 - < RF state"]
    #[inline(always)]
    pub fn rf_state(&self) -> RfStateR {
        RfStateR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:22 - < MCU state"]
    #[inline(always)]
    pub fn mcu_state(&self) -> McuStateR {
        McuStateR::new(((self.bits >> 20) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < RF software sequence enable"]
    #[inline(always)]
    pub fn rfswen(&mut self) -> RfswenW<'_, RfctlSpec> {
        RfswenW::new(self, 0)
    }
    #[doc = "Bit 1 - < software force start, open RF power"]
    #[inline(always)]
    pub fn rffs(&mut self) -> RffsW<'_, RfctlSpec> {
        RffsW::new(self, 1)
    }
    #[doc = "Bit 2 - < software force close, close RF power"]
    #[inline(always)]
    pub fn rffc(&mut self) -> RffcW<'_, RfctlSpec> {
        RffcW::new(self, 2)
    }
    #[doc = "Bit 3 - < software force open, open MCU PLL power"]
    #[inline(always)]
    pub fn mcu_pllup(&mut self) -> McuPllupW<'_, RfctlSpec> {
        McuPllupW::new(self, 3)
    }
    #[doc = "Bit 4 - < software force close, close MCU PLL power"]
    #[inline(always)]
    pub fn mcu_plldown(&mut self) -> McuPlldownW<'_, RfctlSpec> {
        McuPlldownW::new(self, 4)
    }
    #[doc = "Bit 5 - < BLE software sequence enable"]
    #[inline(always)]
    pub fn bleswen(&mut self) -> BleswenW<'_, RfctlSpec> {
        BleswenW::new(self, 5)
    }
    #[doc = "Bits 16:19 - < RF state"]
    #[inline(always)]
    pub fn rf_state(&mut self) -> RfStateW<'_, RfctlSpec> {
        RfStateW::new(self, 16)
    }
    #[doc = "Bits 20:22 - < MCU state"]
    #[inline(always)]
    pub fn mcu_state(&mut self) -> McuStateW<'_, RfctlSpec> {
        McuStateW::new(self, 20)
    }
}
#[doc = "< PMU RF control register\n\nYou can [`read`](crate::Reg::read) this register and get [`rfctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rfctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RfctlSpec;
impl crate::RegisterSpec for RfctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rfctl::R`](R) reader structure"]
impl crate::Readable for RfctlSpec {}
#[doc = "`write(|w| ..)` method takes [`rfctl::W`](W) writer structure"]
impl crate::Writable for RfctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rfctl to value 0"]
impl crate::Resettable for RfctlSpec {}
