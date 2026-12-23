#[doc = "Register `ctl0` reader"]
pub type R = crate::R<Ctl0Spec>;
#[doc = "Register `ctl0` writer"]
pub type W = crate::W<Ctl0Spec>;
#[doc = "Field `ldolp` reader - < LDO low power mode"]
pub type LdolpR = crate::BitReader;
#[doc = "Field `ldolp` writer - < LDO low power mode"]
pub type LdolpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stbmod` reader - < standby mode"]
pub type StbmodR = crate::BitReader;
#[doc = "Field `stbmod` writer - < standby mode"]
pub type StbmodW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wurst` reader - < wakeup flag reset"]
pub type WurstR = crate::BitReader;
#[doc = "Field `wurst` writer - < wakeup flag reset"]
pub type WurstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stbrst` reader - < standby flag reset"]
pub type StbrstR = crate::BitReader;
#[doc = "Field `stbrst` writer - < standby flag reset"]
pub type StbrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lvden` reader - < low voltage detector enable"]
pub type LvdenR = crate::BitReader;
#[doc = "Field `lvden` writer - < low voltage detector enable"]
pub type LvdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lvdt` reader - < low voltage detector threshold"]
pub type LvdtR = crate::FieldReader;
#[doc = "Field `lvdt` writer - < low voltage detector threshold"]
pub type LvdtW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `bkpwen` reader - < Backup Domain write enable"]
pub type BkpwenR = crate::BitReader;
#[doc = "Field `bkpwen` writer - < Backup Domain write enable"]
pub type BkpwenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldlp` reader - < low-driver mode when use low power LDO"]
pub type LdlpR = crate::BitReader;
#[doc = "Field `ldlp` writer - < low-driver mode when use low power LDO"]
pub type LdlpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ldnp` reader - < low-driver mode when use normal power LDO"]
pub type LdnpR = crate::BitReader;
#[doc = "Field `ldnp` writer - < low-driver mode when use normal power LDO"]
pub type LdnpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `lden` reader - < low-driver mode enable in deep-sleep mode"]
pub type LdenR = crate::FieldReader;
#[doc = "Field `lden` writer - < low-driver mode enable in deep-sleep mode"]
pub type LdenW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0 - < LDO low power mode"]
    #[inline(always)]
    pub fn ldolp(&self) -> LdolpR {
        LdolpR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < standby mode"]
    #[inline(always)]
    pub fn stbmod(&self) -> StbmodR {
        StbmodR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < wakeup flag reset"]
    #[inline(always)]
    pub fn wurst(&self) -> WurstR {
        WurstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < standby flag reset"]
    #[inline(always)]
    pub fn stbrst(&self) -> StbrstR {
        StbrstR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < low voltage detector enable"]
    #[inline(always)]
    pub fn lvden(&self) -> LvdenR {
        LvdenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - < low voltage detector threshold"]
    #[inline(always)]
    pub fn lvdt(&self) -> LvdtR {
        LvdtR::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8 - < Backup Domain write enable"]
    #[inline(always)]
    pub fn bkpwen(&self) -> BkpwenR {
        BkpwenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 10 - < low-driver mode when use low power LDO"]
    #[inline(always)]
    pub fn ldlp(&self) -> LdlpR {
        LdlpR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < low-driver mode when use normal power LDO"]
    #[inline(always)]
    pub fn ldnp(&self) -> LdnpR {
        LdnpR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 18:19 - < low-driver mode enable in deep-sleep mode"]
    #[inline(always)]
    pub fn lden(&self) -> LdenR {
        LdenR::new(((self.bits >> 18) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < LDO low power mode"]
    #[inline(always)]
    pub fn ldolp(&mut self) -> LdolpW<'_, Ctl0Spec> {
        LdolpW::new(self, 0)
    }
    #[doc = "Bit 1 - < standby mode"]
    #[inline(always)]
    pub fn stbmod(&mut self) -> StbmodW<'_, Ctl0Spec> {
        StbmodW::new(self, 1)
    }
    #[doc = "Bit 2 - < wakeup flag reset"]
    #[inline(always)]
    pub fn wurst(&mut self) -> WurstW<'_, Ctl0Spec> {
        WurstW::new(self, 2)
    }
    #[doc = "Bit 3 - < standby flag reset"]
    #[inline(always)]
    pub fn stbrst(&mut self) -> StbrstW<'_, Ctl0Spec> {
        StbrstW::new(self, 3)
    }
    #[doc = "Bit 4 - < low voltage detector enable"]
    #[inline(always)]
    pub fn lvden(&mut self) -> LvdenW<'_, Ctl0Spec> {
        LvdenW::new(self, 4)
    }
    #[doc = "Bits 5:7 - < low voltage detector threshold"]
    #[inline(always)]
    pub fn lvdt(&mut self) -> LvdtW<'_, Ctl0Spec> {
        LvdtW::new(self, 5)
    }
    #[doc = "Bit 8 - < Backup Domain write enable"]
    #[inline(always)]
    pub fn bkpwen(&mut self) -> BkpwenW<'_, Ctl0Spec> {
        BkpwenW::new(self, 8)
    }
    #[doc = "Bit 10 - < low-driver mode when use low power LDO"]
    #[inline(always)]
    pub fn ldlp(&mut self) -> LdlpW<'_, Ctl0Spec> {
        LdlpW::new(self, 10)
    }
    #[doc = "Bit 11 - < low-driver mode when use normal power LDO"]
    #[inline(always)]
    pub fn ldnp(&mut self) -> LdnpW<'_, Ctl0Spec> {
        LdnpW::new(self, 11)
    }
    #[doc = "Bits 18:19 - < low-driver mode enable in deep-sleep mode"]
    #[inline(always)]
    pub fn lden(&mut self) -> LdenW<'_, Ctl0Spec> {
        LdenW::new(self, 18)
    }
}
#[doc = "< PMU control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ctl0Spec;
impl crate::RegisterSpec for Ctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl0::R`](R) reader structure"]
impl crate::Readable for Ctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`ctl0::W`](W) writer structure"]
impl crate::Writable for Ctl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl0 to value 0"]
impl crate::Resettable for Ctl0Spec {}
