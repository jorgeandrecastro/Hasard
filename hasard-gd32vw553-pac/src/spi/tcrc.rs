#[doc = "Register `tcrc` reader"]
pub type R = crate::R<TcrcSpec>;
#[doc = "Register `tcrc` writer"]
pub type W = crate::W<TcrcSpec>;
#[doc = "Field `tcrc` reader - < TX CRC value"]
pub type TcrcR = crate::FieldReader<u16>;
#[doc = "Field `tcrc` writer - < TX CRC value"]
pub type TcrcW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < TX CRC value"]
    #[inline(always)]
    pub fn tcrc(&self) -> TcrcR {
        TcrcR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < TX CRC value"]
    #[inline(always)]
    pub fn tcrc(&mut self) -> TcrcW<'_, TcrcSpec> {
        TcrcW::new(self, 0)
    }
}
#[doc = "< SPI transmit CRC register\n\nYou can [`read`](crate::Reg::read) this register and get [`tcrc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tcrc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TcrcSpec;
impl crate::RegisterSpec for TcrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tcrc::R`](R) reader structure"]
impl crate::Readable for TcrcSpec {}
#[doc = "`write(|w| ..)` method takes [`tcrc::W`](W) writer structure"]
impl crate::Writable for TcrcSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tcrc to value 0"]
impl crate::Resettable for TcrcSpec {}
