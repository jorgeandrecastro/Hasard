#[doc = "Register `channel_state` reader"]
pub type R = crate::R<ChannelStateSpec>;
#[doc = "Register `channel_state` writer"]
pub type W = crate::W<ChannelStateSpec>;
#[doc = "Field `dma_enabledchannels` reader - "]
pub type DmaEnabledchannelsR = crate::FieldReader;
#[doc = "Field `dma_enabledchannels` writer - "]
pub type DmaEnabledchannelsW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_enabledchannels(&self) -> DmaEnabledchannelsR {
        DmaEnabledchannelsR::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dma_enabledchannels(&mut self) -> DmaEnabledchannelsW<'_, ChannelStateSpec> {
        DmaEnabledchannelsW::new(self, 0)
    }
}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`channel_state::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`channel_state::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ChannelStateSpec;
impl crate::RegisterSpec for ChannelStateSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`channel_state::R`](R) reader structure"]
impl crate::Readable for ChannelStateSpec {}
#[doc = "`write(|w| ..)` method takes [`channel_state::W`](W) writer structure"]
impl crate::Writable for ChannelStateSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets channel_state to value 0"]
impl crate::Resettable for ChannelStateSpec {}
