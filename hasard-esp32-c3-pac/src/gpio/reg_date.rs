#[doc = "Register `REG_DATE` reader"]
pub type R = crate::R<RegDateSpec>;
#[doc = "Register `REG_DATE` writer"]
pub type W = crate::W<RegDateSpec>;
#[doc = "Field `REG_DATE` reader - version register"]
pub type RegDateR = crate::FieldReader<u32>;
#[doc = "Field `REG_DATE` writer - version register"]
pub type RegDateW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
impl R {
    #[doc = "Bits 0:27 - version register"]
    #[inline(always)]
    pub fn reg_date(&self) -> RegDateR {
        RegDateR::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Bits 0:27 - version register"]
    #[inline(always)]
    pub fn reg_date(&mut self) -> RegDateW<'_, RegDateSpec> {
        RegDateW::new(self, 0)
    }
}
#[doc = "GPIO version register\n\nYou can [`read`](crate::Reg::read) this register and get [`reg_date::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`reg_date::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RegDateSpec;
impl crate::RegisterSpec for RegDateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`reg_date::R`](R) reader structure"]
impl crate::Readable for RegDateSpec {}
#[doc = "`write(|w| ..)` method takes [`reg_date::W`](W) writer structure"]
impl crate::Writable for RegDateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REG_DATE to value 0x0200_6130"]
impl crate::Resettable for RegDateSpec {
    const RESET_VALUE: u32 = 0x0200_6130;
}
