#[doc = "Register `rcrc` reader"]
pub type R = crate::R<RcrcSpec>;
#[doc = "Register `rcrc` writer"]
pub type W = crate::W<RcrcSpec>;
#[doc = "Field `rcrc` reader - < RX CRC value"]
pub type RcrcR = crate::FieldReader<u16>;
#[doc = "Field `rcrc` writer - < RX CRC value"]
pub type RcrcW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < RX CRC value"]
    #[inline(always)]
    pub fn rcrc(&self) -> RcrcR {
        RcrcR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < RX CRC value"]
    #[inline(always)]
    pub fn rcrc(&mut self) -> RcrcW<'_, RcrcSpec> {
        RcrcW::new(self, 0)
    }
}
#[doc = "< SPI receive CRC register\n\nYou can [`read`](crate::Reg::read) this register and get [`rcrc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rcrc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RcrcSpec;
impl crate::RegisterSpec for RcrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rcrc::R`](R) reader structure"]
impl crate::Readable for RcrcSpec {}
#[doc = "`write(|w| ..)` method takes [`rcrc::W`](W) writer structure"]
impl crate::Writable for RcrcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rcrc to value 0"]
impl crate::Resettable for RcrcSpec {}
