#[doc = "Register `ctrl_reg` reader"]
pub type R = crate::R<CtrlRegSpec>;
#[doc = "Register `ctrl_reg` writer"]
pub type W = crate::W<CtrlRegSpec>;
#[doc = "Field `wdt_period` reader - "]
pub type WdtPeriodR = crate::FieldReader<u16>;
#[doc = "Field `wdt_period` writer - "]
pub type WdtPeriodW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `wdt_key` reader - "]
pub type WdtKeyR = crate::FieldReader;
#[doc = "Field `wdt_key` writer - "]
pub type WdtKeyW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn wdt_period(&self) -> WdtPeriodR {
        WdtPeriodR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn wdt_key(&self) -> WdtKeyR {
        WdtKeyR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn wdt_period(&mut self) -> WdtPeriodW<'_, CtrlRegSpec> {
        WdtPeriodW::new(self, 0)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn wdt_key(&mut self) -> WdtKeyW<'_, CtrlRegSpec> {
        WdtKeyW::new(self, 16)
    }
}
#[doc = "ctrl_reg register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl_reg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl_reg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtrlRegSpec;
impl crate::RegisterSpec for CtrlRegSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctrl_reg::R`](R) reader structure"]
impl crate::Readable for CtrlRegSpec {}
#[doc = "`write(|w| ..)` method takes [`ctrl_reg::W`](W) writer structure"]
impl crate::Writable for CtrlRegSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctrl_reg to value 0"]
impl crate::Resettable for CtrlRegSpec {}
