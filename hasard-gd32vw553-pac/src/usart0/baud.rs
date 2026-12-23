#[doc = "Register `baud` reader"]
pub type R = crate::R<BaudSpec>;
#[doc = "Register `baud` writer"]
pub type W = crate::W<BaudSpec>;
#[doc = "Field `fradiv` reader - < fraction of baud-rate divider"]
pub type FradivR = crate::FieldReader;
#[doc = "Field `fradiv` writer - < fraction of baud-rate divider"]
pub type FradivW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `intdiv` reader - < integer of baud-rate divider"]
pub type IntdivR = crate::FieldReader<u16>;
#[doc = "Field `intdiv` writer - < integer of baud-rate divider"]
pub type IntdivW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:3 - < fraction of baud-rate divider"]
    #[inline(always)]
    pub fn fradiv(&self) -> FradivR {
        FradivR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:15 - < integer of baud-rate divider"]
    #[inline(always)]
    pub fn intdiv(&self) -> IntdivR {
        IntdivR::new(((self.bits >> 4) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:3 - < fraction of baud-rate divider"]
    #[inline(always)]
    pub fn fradiv(&mut self) -> FradivW<'_, BaudSpec> {
        FradivW::new(self, 0)
    }
    #[doc = "Bits 4:15 - < integer of baud-rate divider"]
    #[inline(always)]
    pub fn intdiv(&mut self) -> IntdivW<'_, BaudSpec> {
        IntdivW::new(self, 4)
    }
}
#[doc = "< USART baud rate register\n\nYou can [`read`](crate::Reg::read) this register and get [`baud::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`baud::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BaudSpec;
impl crate::RegisterSpec for BaudSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`baud::R`](R) reader structure"]
impl crate::Readable for BaudSpec {}
#[doc = "`write(|w| ..)` method takes [`baud::W`](W) writer structure"]
impl crate::Writable for BaudSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets baud to value 0"]
impl crate::Resettable for BaudSpec {}
