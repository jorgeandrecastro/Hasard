#[doc = "Register `wut` reader"]
pub type R = crate::R<WutSpec>;
#[doc = "Register `wut` writer"]
pub type W = crate::W<WutSpec>;
#[doc = "Field `wtrv` reader - < auto wakeup timer reloads value"]
pub type WtrvR = crate::FieldReader<u16>;
#[doc = "Field `wtrv` writer - < auto wakeup timer reloads value"]
pub type WtrvW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - < auto wakeup timer reloads value"]
    #[inline(always)]
    pub fn wtrv(&self) -> WtrvR {
        WtrvR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - < auto wakeup timer reloads value"]
    #[inline(always)]
    pub fn wtrv(&mut self) -> WtrvW<'_, WutSpec> {
        WtrvW::new(self, 0)
    }
}
#[doc = "< RTC wakeup timer regiser\n\nYou can [`read`](crate::Reg::read) this register and get [`wut::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wut::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WutSpec;
impl crate::RegisterSpec for WutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wut::R`](R) reader structure"]
impl crate::Readable for WutSpec {}
#[doc = "`write(|w| ..)` method takes [`wut::W`](W) writer structure"]
impl crate::Writable for WutSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets wut to value 0"]
impl crate::Resettable for WutSpec {}
