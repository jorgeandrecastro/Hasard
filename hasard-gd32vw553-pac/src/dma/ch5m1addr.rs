#[doc = "Register `ch5m1addr` reader"]
pub type R = crate::R<Ch5m1addrSpec>;
#[doc = "Register `ch5m1addr` writer"]
pub type W = crate::W<Ch5m1addrSpec>;
#[doc = "Field `m0addr` reader - < memory 1 base address"]
pub type M0addrR = crate::FieldReader<u32>;
#[doc = "Field `m0addr` writer - < memory 1 base address"]
pub type M0addrW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < memory 1 base address"]
    #[inline(always)]
    pub fn m0addr(&self) -> M0addrR {
        M0addrR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < memory 1 base address"]
    #[inline(always)]
    pub fn m0addr(&mut self) -> M0addrW<'_, Ch5m1addrSpec> {
        M0addrW::new(self, 0)
    }
}
#[doc = "< DMA channel 5 memory 1 base address register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch5m1addr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch5m1addr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch5m1addrSpec;
impl crate::RegisterSpec for Ch5m1addrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch5m1addr::R`](R) reader structure"]
impl crate::Readable for Ch5m1addrSpec {}
#[doc = "`write(|w| ..)` method takes [`ch5m1addr::W`](W) writer structure"]
impl crate::Writable for Ch5m1addrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ch5m1addr to value 0"]
impl crate::Resettable for Ch5m1addrSpec {}
