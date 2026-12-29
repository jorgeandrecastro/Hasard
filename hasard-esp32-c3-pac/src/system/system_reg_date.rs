#[doc = "Register `SYSTEM_REG_DATE` reader"]
pub type R = crate::R<SystemRegDateSpec>;
#[doc = "Register `SYSTEM_REG_DATE` writer"]
pub type W = crate::W<SystemRegDateSpec>;
#[doc = "Field `SYSTEM_REG_DATE` reader - reg_system_reg_date"]
pub type SystemRegDateR = crate::FieldReader<u32>;
#[doc = "Field `SYSTEM_REG_DATE` writer - reg_system_reg_date"]
pub type SystemRegDateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - reg_system_reg_date"]
    #[inline(always)]
    pub fn system_reg_date(&self) -> SystemRegDateR {
        SystemRegDateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - reg_system_reg_date"]
    #[inline(always)]
    pub fn system_reg_date(&mut self) -> SystemRegDateW<'_, SystemRegDateSpec> {
        SystemRegDateW::new(self, 0)
    }
}
#[doc = "Version register\n\nYou can [`read`](crate::Reg::read) this register and get [`system_reg_date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`system_reg_date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SystemRegDateSpec;
impl crate::RegisterSpec for SystemRegDateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`system_reg_date::R`](R) reader structure"]
impl crate::Readable for SystemRegDateSpec {}
#[doc = "`write(|w| ..)` method takes [`system_reg_date::W`](W) writer structure"]
impl crate::Writable for SystemRegDateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SYSTEM_REG_DATE to value 0x0200_7150"]
impl crate::Resettable for SystemRegDateSpec {
    const RESET_VALUE: u32 = 0x0200_7150;
}
