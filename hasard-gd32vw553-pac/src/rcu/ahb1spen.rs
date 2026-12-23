#[doc = "Register `ahb1spen` reader"]
pub type R = crate::R<Ahb1spenSpec>;
#[doc = "Register `ahb1spen` writer"]
pub type W = crate::W<Ahb1spenSpec>;
#[doc = "Field `fmcspen` reader - < enable FMC clock when sleep mode"]
pub type FmcspenR = crate::BitReader;
#[doc = "Field `fmcspen` writer - < enable FMC clock when sleep mode"]
pub type FmcspenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 15 - < enable FMC clock when sleep mode"]
    #[inline(always)]
    pub fn fmcspen(&self) -> FmcspenR {
        FmcspenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 15 - < enable FMC clock when sleep mode"]
    #[inline(always)]
    pub fn fmcspen(&mut self) -> FmcspenW<'_, Ahb1spenSpec> {
        FmcspenW::new(self, 15)
    }
}
#[doc = "< AHB1 sleep mode enable register\n\nYou can [`read`](crate::Reg::read) this register and get [`ahb1spen::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ahb1spen::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ahb1spenSpec;
impl crate::RegisterSpec for Ahb1spenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ahb1spen::R`](R) reader structure"]
impl crate::Readable for Ahb1spenSpec {}
#[doc = "`write(|w| ..)` method takes [`ahb1spen::W`](W) writer structure"]
impl crate::Writable for Ahb1spenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ahb1spen to value 0"]
impl crate::Resettable for Ahb1spenSpec {}
