#[doc = "Register `conf` reader"]
pub type R = crate::R<ConfSpec>;
#[doc = "Register `conf` writer"]
pub type W = crate::W<ConfSpec>;
#[doc = "Field `flash_clk_conf` reader - "]
pub type FlashClkConfR = crate::FieldReader;
#[doc = "Field `flash_clk_conf` writer - "]
pub type FlashClkConfW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `model_sel` reader - "]
pub type ModelSelR = crate::FieldReader;
#[doc = "Field `model_sel` writer - "]
pub type ModelSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `fwren_flash_cpu` reader - "]
pub type FwrenFlashCpuR = crate::BitReader;
#[doc = "Field `fwren_flash_cpu` writer - "]
pub type FwrenFlashCpuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wrsr_data` reader - "]
pub type WrsrDataR = crate::FieldReader<u16>;
#[doc = "Field `wrsr_data` writer - "]
pub type WrsrDataW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `crc_en` reader - "]
pub type CrcEnR = crate::BitReader;
#[doc = "Field `crc_en` writer - "]
pub type CrcEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn flash_clk_conf(&self) -> FlashClkConfR {
        FlashClkConfR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn model_sel(&self) -> ModelSelR {
        ModelSelR::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn fwren_flash_cpu(&self) -> FwrenFlashCpuR {
        FwrenFlashCpuR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:25"]
    #[inline(always)]
    pub fn wrsr_data(&self) -> WrsrDataR {
        WrsrDataR::new(((self.bits >> 10) & 0xffff) as u16)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn crc_en(&self) -> CrcEnR {
        CrcEnR::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn flash_clk_conf(&mut self) -> FlashClkConfW<'_, ConfSpec> {
        FlashClkConfW::new(self, 0)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn model_sel(&mut self) -> ModelSelW<'_, ConfSpec> {
        ModelSelW::new(self, 4)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn fwren_flash_cpu(&mut self) -> FwrenFlashCpuW<'_, ConfSpec> {
        FwrenFlashCpuW::new(self, 9)
    }
    #[doc = "Bits 10:25"]
    #[inline(always)]
    pub fn wrsr_data(&mut self) -> WrsrDataW<'_, ConfSpec> {
        WrsrDataW::new(self, 10)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn crc_en(&mut self) -> CrcEnW<'_, ConfSpec> {
        CrcEnW::new(self, 26)
    }
}
#[doc = "conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ConfSpec;
impl crate::RegisterSpec for ConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`conf::R`](R) reader structure"]
impl crate::Readable for ConfSpec {}
#[doc = "`write(|w| ..)` method takes [`conf::W`](W) writer structure"]
impl crate::Writable for ConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets conf to value 0"]
impl crate::Resettable for ConfSpec {}
