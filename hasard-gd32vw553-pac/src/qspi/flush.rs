#[doc = "Register `flush` reader"]
pub type R = crate::R<FlushSpec>;
#[doc = "Register `flush` writer"]
pub type W = crate::W<FlushSpec>;
#[doc = "Field `flush` reader - < used to flush all QSPI interval FIFO"]
pub type FlushR = crate::BitReader;
#[doc = "Field `flush` writer - < used to flush all QSPI interval FIFO"]
pub type FlushW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < used to flush all QSPI interval FIFO"]
    #[inline(always)]
    pub fn flush(&self) -> FlushR {
        FlushR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < used to flush all QSPI interval FIFO"]
    #[inline(always)]
    pub fn flush(&mut self) -> FlushW<'_, FlushSpec> {
        FlushW::new(self, 0)
    }
}
#[doc = "< QSPI FIFO flush register\n\nYou can [`read`](crate::Reg::read) this register and get [`flush::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`flush::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FlushSpec;
impl crate::RegisterSpec for FlushSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`flush::R`](R) reader structure"]
impl crate::Readable for FlushSpec {}
#[doc = "`write(|w| ..)` method takes [`flush::W`](W) writer structure"]
impl crate::Writable for FlushSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets flush to value 0"]
impl crate::Resettable for FlushSpec {}
