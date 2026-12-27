#[doc = "Register `pw_conf` reader"]
pub type R = crate::R<PwConfSpec>;
#[doc = "Register `pw_conf` writer"]
pub type W = crate::W<PwConfSpec>;
#[doc = "Field `flash_pw_mem_data` reader - "]
pub type FlashPwMemDataR = crate::FieldReader;
#[doc = "Field `flash_pw_mem_data` writer - "]
pub type FlashPwMemDataW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `cpu_data_wr` reader - "]
pub type CpuDataWrR = crate::BitReader;
#[doc = "Field `cpu_data_wr` writer - "]
pub type CpuDataWrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `flash_pw_mem_clr` reader - "]
pub type FlashPwMemClrR = crate::BitReader;
#[doc = "Field `flash_pw_mem_clr` writer - "]
pub type FlashPwMemClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn flash_pw_mem_data(&self) -> FlashPwMemDataR {
        FlashPwMemDataR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn cpu_data_wr(&self) -> CpuDataWrR {
        CpuDataWrR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn flash_pw_mem_clr(&self) -> FlashPwMemClrR {
        FlashPwMemClrR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn flash_pw_mem_data(&mut self) -> FlashPwMemDataW<'_, PwConfSpec> {
        FlashPwMemDataW::new(self, 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn cpu_data_wr(&mut self) -> CpuDataWrW<'_, PwConfSpec> {
        CpuDataWrW::new(self, 9)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn flash_pw_mem_clr(&mut self) -> FlashPwMemClrW<'_, PwConfSpec> {
        FlashPwMemClrW::new(self, 31)
    }
}
#[doc = "pw_conf register\n\nYou can [`read`](crate::Reg::read) this register and get [`pw_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pw_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PwConfSpec;
impl crate::RegisterSpec for PwConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pw_conf::R`](R) reader structure"]
impl crate::Readable for PwConfSpec {}
#[doc = "`write(|w| ..)` method takes [`pw_conf::W`](W) writer structure"]
impl crate::Writable for PwConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets pw_conf to value 0"]
impl crate::Resettable for PwConfSpec {}
