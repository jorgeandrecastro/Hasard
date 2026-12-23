#[doc = "Register `ch2cnt` reader"]
pub type R = crate::R<Ch2cntSpec>;
#[doc = "Register `ch2cnt` writer"]
pub type W = crate::W<Ch2cntSpec>;
#[doc = "Field `cnt` reader - < transfer counter"]
pub type CntR = crate::FieldReader<u16>;
#[doc = "Field `cnt` writer - < transfer counter"]
pub type CntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < transfer counter"]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < transfer counter"]
    #[inline(always)]
    pub fn cnt(&mut self) -> CntW<'_, Ch2cntSpec> {
        CntW::new(self, 0)
    }
}
#[doc = "< DMA channel 2 counter register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch2cnt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch2cnt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch2cntSpec;
impl crate::RegisterSpec for Ch2cntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch2cnt::R`](R) reader structure"]
impl crate::Readable for Ch2cntSpec {}
#[doc = "`write(|w| ..)` method takes [`ch2cnt::W`](W) writer structure"]
impl crate::Writable for Ch2cntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ch2cnt to value 0"]
impl crate::Resettable for Ch2cntSpec {}
