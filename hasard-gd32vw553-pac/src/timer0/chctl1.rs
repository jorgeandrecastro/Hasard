#[doc = "Register `chctl1` reader"]
pub type R = crate::R<Chctl1Spec>;
#[doc = "Register `chctl1` writer"]
pub type W = crate::W<Chctl1Spec>;
#[doc = "Field `ch2ms` reader - < channel 2 mode selection"]
pub type Ch2msR = crate::FieldReader;
#[doc = "Field `ch2ms` writer - < channel 2 mode selection"]
pub type Ch2msW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ch2comfen` reader - < channel 2 output compare fast enable"]
pub type Ch2comfenR = crate::BitReader;
#[doc = "Field `ch2comfen` writer - < channel 2 output compare fast enable"]
pub type Ch2comfenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch2comsen` reader - < channel 2 output compare shadow enable"]
pub type Ch2comsenR = crate::BitReader;
#[doc = "Field `ch2comsen` writer - < channel 2 output compare shadow enable"]
pub type Ch2comsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch2comctl` reader - < channel 2 output compare control"]
pub type Ch2comctlR = crate::FieldReader;
#[doc = "Field `ch2comctl` writer - < channel 2 output compare control"]
pub type Ch2comctlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ch2comcen` reader - < channel 2 output compare clear enable"]
pub type Ch2comcenR = crate::BitReader;
#[doc = "Field `ch2comcen` writer - < channel 2 output compare clear enable"]
pub type Ch2comcenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch3ms` reader - < channel 3 mode selection"]
pub type Ch3msR = crate::FieldReader;
#[doc = "Field `ch3ms` writer - < channel 3 mode selection"]
pub type Ch3msW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `ch3comfen` reader - < channel 3 output compare fast enable"]
pub type Ch3comfenR = crate::BitReader;
#[doc = "Field `ch3comfen` writer - < channel 3 output compare fast enable"]
pub type Ch3comfenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch3comsen` reader - < channel 3 output compare shadow enable"]
pub type Ch3comsenR = crate::BitReader;
#[doc = "Field `ch3comsen` writer - < channel 3 output compare shadow enable"]
pub type Ch3comsenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ch3comctl` reader - < channel 3 output compare control"]
pub type Ch3comctlR = crate::FieldReader;
#[doc = "Field `ch3comctl` writer - < channel 3 output compare control"]
pub type Ch3comctlW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `ch3comcen` reader - < channel 3 output compare clear enable"]
pub type Ch3comcenR = crate::BitReader;
#[doc = "Field `ch3comcen` writer - < channel 3 output compare clear enable"]
pub type Ch3comcenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:1 - < channel 2 mode selection"]
    #[inline(always)]
    pub fn ch2ms(&self) -> Ch2msR {
        Ch2msR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - < channel 2 output compare fast enable"]
    #[inline(always)]
    pub fn ch2comfen(&self) -> Ch2comfenR {
        Ch2comfenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < channel 2 output compare shadow enable"]
    #[inline(always)]
    pub fn ch2comsen(&self) -> Ch2comsenR {
        Ch2comsenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - < channel 2 output compare control"]
    #[inline(always)]
    pub fn ch2comctl(&self) -> Ch2comctlR {
        Ch2comctlR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - < channel 2 output compare clear enable"]
    #[inline(always)]
    pub fn ch2comcen(&self) -> Ch2comcenR {
        Ch2comcenR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - < channel 3 mode selection"]
    #[inline(always)]
    pub fn ch3ms(&self) -> Ch3msR {
        Ch3msR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - < channel 3 output compare fast enable"]
    #[inline(always)]
    pub fn ch3comfen(&self) -> Ch3comfenR {
        Ch3comfenR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - < channel 3 output compare shadow enable"]
    #[inline(always)]
    pub fn ch3comsen(&self) -> Ch3comsenR {
        Ch3comsenR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:14 - < channel 3 output compare control"]
    #[inline(always)]
    pub fn ch3comctl(&self) -> Ch3comctlR {
        Ch3comctlR::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - < channel 3 output compare clear enable"]
    #[inline(always)]
    pub fn ch3comcen(&self) -> Ch3comcenR {
        Ch3comcenR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - < channel 2 mode selection"]
    #[inline(always)]
    pub fn ch2ms(&mut self) -> Ch2msW<'_, Chctl1Spec> {
        Ch2msW::new(self, 0)
    }
    #[doc = "Bit 2 - < channel 2 output compare fast enable"]
    #[inline(always)]
    pub fn ch2comfen(&mut self) -> Ch2comfenW<'_, Chctl1Spec> {
        Ch2comfenW::new(self, 2)
    }
    #[doc = "Bit 3 - < channel 2 output compare shadow enable"]
    #[inline(always)]
    pub fn ch2comsen(&mut self) -> Ch2comsenW<'_, Chctl1Spec> {
        Ch2comsenW::new(self, 3)
    }
    #[doc = "Bits 4:6 - < channel 2 output compare control"]
    #[inline(always)]
    pub fn ch2comctl(&mut self) -> Ch2comctlW<'_, Chctl1Spec> {
        Ch2comctlW::new(self, 4)
    }
    #[doc = "Bit 7 - < channel 2 output compare clear enable"]
    #[inline(always)]
    pub fn ch2comcen(&mut self) -> Ch2comcenW<'_, Chctl1Spec> {
        Ch2comcenW::new(self, 7)
    }
    #[doc = "Bits 8:9 - < channel 3 mode selection"]
    #[inline(always)]
    pub fn ch3ms(&mut self) -> Ch3msW<'_, Chctl1Spec> {
        Ch3msW::new(self, 8)
    }
    #[doc = "Bit 10 - < channel 3 output compare fast enable"]
    #[inline(always)]
    pub fn ch3comfen(&mut self) -> Ch3comfenW<'_, Chctl1Spec> {
        Ch3comfenW::new(self, 10)
    }
    #[doc = "Bit 11 - < channel 3 output compare shadow enable"]
    #[inline(always)]
    pub fn ch3comsen(&mut self) -> Ch3comsenW<'_, Chctl1Spec> {
        Ch3comsenW::new(self, 11)
    }
    #[doc = "Bits 12:14 - < channel 3 output compare control"]
    #[inline(always)]
    pub fn ch3comctl(&mut self) -> Ch3comctlW<'_, Chctl1Spec> {
        Ch3comctlW::new(self, 12)
    }
    #[doc = "Bit 15 - < channel 3 output compare clear enable"]
    #[inline(always)]
    pub fn ch3comcen(&mut self) -> Ch3comcenW<'_, Chctl1Spec> {
        Ch3comcenW::new(self, 15)
    }
}
#[doc = "< TIMER channel control register 1\n\nYou can [`read`](crate::Reg::read) this register and get [`chctl1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`chctl1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Chctl1Spec;
impl crate::RegisterSpec for Chctl1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`chctl1::R`](R) reader structure"]
impl crate::Readable for Chctl1Spec {}
#[doc = "`write(|w| ..)` method takes [`chctl1::W`](W) writer structure"]
impl crate::Writable for Chctl1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets chctl1 to value 0"]
impl crate::Resettable for Chctl1Spec {}
