#[doc = "Register `ahb3en` reader"]
pub type R = crate::R<Ahb3enSpec>;
#[doc = "Register `ahb3en` writer"]
pub type W = crate::W<Ahb3enSpec>;
#[doc = "Field `qspien` reader - < QSPI clock enable"]
pub type QspienR = crate::BitReader;
#[doc = "Field `qspien` writer - < QSPI clock enable"]
pub type QspienW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - < QSPI clock enable"]
    #[inline(always)]
    pub fn qspien(&self) -> QspienR {
        QspienR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - < QSPI clock enable"]
    #[inline(always)]
    pub fn qspien(&mut self) -> QspienW<'_, Ahb3enSpec> {
        QspienW::new(self, 1)
    }
}
#[doc = "< AHB3 enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb3en::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb3en::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahb3enSpec;
impl crate::RegisterSpec for Ahb3enSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahb3en::R`](R) reader structure"]
impl crate::Readable for Ahb3enSpec {}
#[doc = "`write(|w| ..)` method takes [`ahb3en::W`](W) writer structure"]
impl crate::Writable for Ahb3enSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ahb3en to value 0"]
impl crate::Resettable for Ahb3enSpec {}
