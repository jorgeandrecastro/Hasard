#[doc = "Register `OUT_CONF1_CH%s` reader"]
pub type R = crate::R<OutConf1ChSpec>;
#[doc = "Register `OUT_CONF1_CH%s` writer"]
pub type W = crate::W<OutConf1ChSpec>;
#[doc = "Field `OUT_CHECK_OWNER` reader - Set this bit to enable checking the owner attribute of the link descriptor."]
pub type OutCheckOwnerR = crate::BitReader;
#[doc = "Field `OUT_CHECK_OWNER` writer - Set this bit to enable checking the owner attribute of the link descriptor."]
pub type OutCheckOwnerW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 12 - Set this bit to enable checking the owner attribute of the link descriptor."]
    #[inline(always)]
    pub fn out_check_owner(&self) -> OutCheckOwnerR {
        OutCheckOwnerR::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 12 - Set this bit to enable checking the owner attribute of the link descriptor."]
    #[inline(always)]
    pub fn out_check_owner(&mut self) -> OutCheckOwnerW<'_, OutConf1ChSpec> {
        OutCheckOwnerW::new(self, 12)
    }
}
#[doc = "DMA_OUT_CONF1_CH%s_REG.\n\nYou can [`read`](crate::Reg::read) this register and get [`out_conf1_ch::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`out_conf1_ch::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OutConf1ChSpec;
impl crate::RegisterSpec for OutConf1ChSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`out_conf1_ch::R`](R) reader structure"]
impl crate::Readable for OutConf1ChSpec {}
#[doc = "`write(|w| ..)` method takes [`out_conf1_ch::W`](W) writer structure"]
impl crate::Writable for OutConf1ChSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets OUT_CONF1_CH%s to value 0"]
impl crate::Resettable for OutConf1ChSpec {}
