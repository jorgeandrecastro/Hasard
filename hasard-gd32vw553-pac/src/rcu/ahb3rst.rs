#[doc = "Register `ahb3rst` reader"]
pub type R = crate::R<Ahb3rstSpec>;
#[doc = "Register `ahb3rst` writer"]
pub type W = crate::W<Ahb3rstSpec>;
#[doc = "Field `qspirst` reader - < QSPI reset"]
pub type QspirstR = crate::BitReader;
#[doc = "Field `qspirst` writer - < QSPI reset"]
pub type QspirstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - < QSPI reset"]
    #[inline(always)]
    pub fn qspirst(&self) -> QspirstR {
        QspirstR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - < QSPI reset"]
    #[inline(always)]
    pub fn qspirst(&mut self) -> QspirstW<'_, Ahb3rstSpec> {
        QspirstW::new(self, 1)
    }
}
#[doc = "< AHB3 reset register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb3rst::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb3rst::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahb3rstSpec;
impl crate::RegisterSpec for Ahb3rstSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahb3rst::R`](R) reader structure"]
impl crate::Readable for Ahb3rstSpec {}
#[doc = "`write(|w| ..)` method takes [`ahb3rst::W`](W) writer structure"]
impl crate::Writable for Ahb3rstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ahb3rst to value 0"]
impl crate::Resettable for Ahb3rstSpec {}
