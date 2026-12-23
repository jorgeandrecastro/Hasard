#[doc = "Register `chctl0` reader"]
pub type R = crate::R<Chctl0Spec>;
#[doc = "Register `chctl0` writer"]
pub type W = crate::W<Chctl0Spec>;
#[doc = "Field `ch0ms` reader - < channel 0 mode selection"]
pub type Ch0msR = crate::FieldReader;
#[doc = "Field `ch0ms` writer - < channel 0 mode selection"]
pub type Ch0msW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ch0comfen` reader - < channel 0 output compare fast enable"]
pub type Ch0comfenR = crate::BitReader;
#[doc = "Field `ch0comfen` writer - < channel 0 output compare fast enable"]
pub type Ch0comfenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch0comsen` reader - < channel 0 output compare shadow enable"]
pub type Ch0comsenR = crate::BitReader;
#[doc = "Field `ch0comsen` writer - < channel 0 output compare shadow enable"]
pub type Ch0comsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch0comctl` reader - < channel 0 output compare control"]
pub type Ch0comctlR = crate::FieldReader;
#[doc = "Field `ch0comctl` writer - < channel 0 output compare control"]
pub type Ch0comctlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ch0comcen` reader - < channel 0 output compare clear enable"]
pub type Ch0comcenR = crate::BitReader;
#[doc = "Field `ch0comcen` writer - < channel 0 output compare clear enable"]
pub type Ch0comcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch1ms` reader - < channel 1 mode selection"]
pub type Ch1msR = crate::FieldReader;
#[doc = "Field `ch1ms` writer - < channel 1 mode selection"]
pub type Ch1msW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ch1comfen` reader - < channel 1 output compare fast enable"]
pub type Ch1comfenR = crate::BitReader;
#[doc = "Field `ch1comfen` writer - < channel 1 output compare fast enable"]
pub type Ch1comfenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch1comsen` reader - < channel 1 output compare shadow enable"]
pub type Ch1comsenR = crate::BitReader;
#[doc = "Field `ch1comsen` writer - < channel 1 output compare shadow enable"]
pub type Ch1comsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch1comctl` reader - < channel 1 output compare control"]
pub type Ch1comctlR = crate::FieldReader;
#[doc = "Field `ch1comctl` writer - < channel 1 output compare control"]
pub type Ch1comctlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ch1comcen` reader - < channel 1 output compare clear enable"]
pub type Ch1comcenR = crate::BitReader;
#[doc = "Field `ch1comcen` writer - < channel 1 output compare clear enable"]
pub type Ch1comcenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - < channel 0 mode selection"]
    #[inline(always)]
    pub fn ch0ms(&self) -> Ch0msR {
        Ch0msR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - < channel 0 output compare fast enable"]
    #[inline(always)]
    pub fn ch0comfen(&self) -> Ch0comfenR {
        Ch0comfenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < channel 0 output compare shadow enable"]
    #[inline(always)]
    pub fn ch0comsen(&self) -> Ch0comsenR {
        Ch0comsenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - < channel 0 output compare control"]
    #[inline(always)]
    pub fn ch0comctl(&self) -> Ch0comctlR {
        Ch0comctlR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - < channel 0 output compare clear enable"]
    #[inline(always)]
    pub fn ch0comcen(&self) -> Ch0comcenR {
        Ch0comcenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - < channel 1 mode selection"]
    #[inline(always)]
    pub fn ch1ms(&self) -> Ch1msR {
        Ch1msR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - < channel 1 output compare fast enable"]
    #[inline(always)]
    pub fn ch1comfen(&self) -> Ch1comfenR {
        Ch1comfenR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < channel 1 output compare shadow enable"]
    #[inline(always)]
    pub fn ch1comsen(&self) -> Ch1comsenR {
        Ch1comsenR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14 - < channel 1 output compare control"]
    #[inline(always)]
    pub fn ch1comctl(&self) -> Ch1comctlR {
        Ch1comctlR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - < channel 1 output compare clear enable"]
    #[inline(always)]
    pub fn ch1comcen(&self) -> Ch1comcenR {
        Ch1comcenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - < channel 0 mode selection"]
    #[inline(always)]
    pub fn ch0ms(&mut self) -> Ch0msW<'_, Chctl0Spec> {
        Ch0msW::new(self, 0)
    }
    #[doc = "Bit 2 - < channel 0 output compare fast enable"]
    #[inline(always)]
    pub fn ch0comfen(&mut self) -> Ch0comfenW<'_, Chctl0Spec> {
        Ch0comfenW::new(self, 2)
    }
    #[doc = "Bit 3 - < channel 0 output compare shadow enable"]
    #[inline(always)]
    pub fn ch0comsen(&mut self) -> Ch0comsenW<'_, Chctl0Spec> {
        Ch0comsenW::new(self, 3)
    }
    #[doc = "Bits 4:6 - < channel 0 output compare control"]
    #[inline(always)]
    pub fn ch0comctl(&mut self) -> Ch0comctlW<'_, Chctl0Spec> {
        Ch0comctlW::new(self, 4)
    }
    #[doc = "Bit 7 - < channel 0 output compare clear enable"]
    #[inline(always)]
    pub fn ch0comcen(&mut self) -> Ch0comcenW<'_, Chctl0Spec> {
        Ch0comcenW::new(self, 7)
    }
    #[doc = "Bits 8:9 - < channel 1 mode selection"]
    #[inline(always)]
    pub fn ch1ms(&mut self) -> Ch1msW<'_, Chctl0Spec> {
        Ch1msW::new(self, 8)
    }
    #[doc = "Bit 10 - < channel 1 output compare fast enable"]
    #[inline(always)]
    pub fn ch1comfen(&mut self) -> Ch1comfenW<'_, Chctl0Spec> {
        Ch1comfenW::new(self, 10)
    }
    #[doc = "Bit 11 - < channel 1 output compare shadow enable"]
    #[inline(always)]
    pub fn ch1comsen(&mut self) -> Ch1comsenW<'_, Chctl0Spec> {
        Ch1comsenW::new(self, 11)
    }
    #[doc = "Bits 12:14 - < channel 1 output compare control"]
    #[inline(always)]
    pub fn ch1comctl(&mut self) -> Ch1comctlW<'_, Chctl0Spec> {
        Ch1comctlW::new(self, 12)
    }
    #[doc = "Bit 15 - < channel 1 output compare clear enable"]
    #[inline(always)]
    pub fn ch1comcen(&mut self) -> Ch1comcenW<'_, Chctl0Spec> {
        Ch1comcenW::new(self, 15)
    }
}
#[doc = "< TIMER channel control register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`chctl0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chctl0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Chctl0Spec;
impl crate::RegisterSpec for Chctl0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chctl0::R`](R) reader structure"]
impl crate::Readable for Chctl0Spec {}
#[doc = "`write(|w| ..)` method takes [`chctl0::W`](W) writer structure"]
impl crate::Writable for Chctl0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets chctl0 to value 0"]
impl crate::Resettable for Chctl0Spec {}
