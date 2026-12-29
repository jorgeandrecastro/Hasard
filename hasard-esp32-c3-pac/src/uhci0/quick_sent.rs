#[doc = "Register `QUICK_SENT` reader"]
pub type R = crate::R<QuickSentSpec>;
#[doc = "Register `QUICK_SENT` writer"]
pub type W = crate::W<QuickSentSpec>;
#[doc = "Field `SINGLE_SEND_NUM` reader - a"]
pub type SingleSendNumR = crate::FieldReader;
#[doc = "Field `SINGLE_SEND_NUM` writer - a"]
pub type SingleSendNumW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `SINGLE_SEND_EN` reader - a"]
pub type SingleSendEnR = crate::BitReader;
#[doc = "Field `SINGLE_SEND_EN` writer - a"]
pub type SingleSendEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ALWAYS_SEND_NUM` reader - a"]
pub type AlwaysSendNumR = crate::FieldReader;
#[doc = "Field `ALWAYS_SEND_NUM` writer - a"]
pub type AlwaysSendNumW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ALWAYS_SEND_EN` reader - a"]
pub type AlwaysSendEnR = crate::BitReader;
#[doc = "Field `ALWAYS_SEND_EN` writer - a"]
pub type AlwaysSendEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - a"]
    #[inline(always)]
    pub fn single_send_num(&self) -> SingleSendNumR {
        SingleSendNumR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn single_send_en(&self) -> SingleSendEnR {
        SingleSendEnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - a"]
    #[inline(always)]
    pub fn always_send_num(&self) -> AlwaysSendNumR {
        AlwaysSendNumR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - a"]
    #[inline(always)]
    pub fn always_send_en(&self) -> AlwaysSendEnR {
        AlwaysSendEnR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - a"]
    #[inline(always)]
    pub fn single_send_num(&mut self) -> SingleSendNumW<'_, QuickSentSpec> {
        SingleSendNumW::new(self, 0)
    }
    #[doc = "Bit 3 - a"]
    #[inline(always)]
    pub fn single_send_en(&mut self) -> SingleSendEnW<'_, QuickSentSpec> {
        SingleSendEnW::new(self, 3)
    }
    #[doc = "Bits 4:6 - a"]
    #[inline(always)]
    pub fn always_send_num(&mut self) -> AlwaysSendNumW<'_, QuickSentSpec> {
        AlwaysSendNumW::new(self, 4)
    }
    #[doc = "Bit 7 - a"]
    #[inline(always)]
    pub fn always_send_en(&mut self) -> AlwaysSendEnW<'_, QuickSentSpec> {
        AlwaysSendEnW::new(self, 7)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`quick_sent::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`quick_sent::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QuickSentSpec;
impl crate::RegisterSpec for QuickSentSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`quick_sent::R`](R) reader structure"]
impl crate::Readable for QuickSentSpec {}
#[doc = "`write(|w| ..)` method takes [`quick_sent::W`](W) writer structure"]
impl crate::Writable for QuickSentSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets QUICK_SENT to value 0"]
impl crate::Resettable for QuickSentSpec {}
