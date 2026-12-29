#[doc = "Register `IN_PRI_CH%s` reader"]
pub type R = crate::R<InPriChSpec>;
#[doc = "Register `IN_PRI_CH%s` writer"]
pub type W = crate::W<InPriChSpec>;
#[doc = "Field `RX_PRI` reader - The priority of Rx channel 0. The larger of the value, the higher of the priority."]
pub type RxPriR = crate::FieldReader;
#[doc = "Field `RX_PRI` writer - The priority of Rx channel 0. The larger of the value, the higher of the priority."]
pub type RxPriW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - The priority of Rx channel 0. The larger of the value, the higher of the priority."]
    #[inline(always)]
    pub fn rx_pri(&self) -> RxPriR {
        RxPriR::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - The priority of Rx channel 0. The larger of the value, the higher of the priority."]
    #[inline(always)]
    pub fn rx_pri(&mut self) -> RxPriW<'_, InPriChSpec> {
        RxPriW::new(self, 0)
    }
}
#[doc = "DMA_IN_PRI_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`in_pri_ch::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`in_pri_ch::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InPriChSpec;
impl crate::RegisterSpec for InPriChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`in_pri_ch::R`](R) reader structure"]
impl crate::Readable for InPriChSpec {}
#[doc = "`write(|w| ..)` method takes [`in_pri_ch::W`](W) writer structure"]
impl crate::Writable for InPriChSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets IN_PRI_CH%s to value 0"]
impl crate::Resettable for InPriChSpec {}
