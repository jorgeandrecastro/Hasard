#[doc = "Register `irda_int_mask` reader"]
pub type R = crate::R<IrdaIntMaskSpec>;
#[doc = "Register `irda_int_mask` writer"]
pub type W = crate::W<IrdaIntMaskSpec>;
#[doc = "Field `irda_end_int` reader - "]
pub type IrdaEndIntR = crate::BitReader;
#[doc = "Field `irda_end_int` writer - "]
pub type IrdaEndIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irda_right_int` reader - "]
pub type IrdaRightIntR = crate::BitReader;
#[doc = "Field `irda_right_int` writer - "]
pub type IrdaRightIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `irda_repeat_int` reader - "]
pub type IrdaRepeatIntR = crate::BitReader;
#[doc = "Field `irda_repeat_int` writer - "]
pub type IrdaRepeatIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `fifo_wren_int` reader - "]
pub type FifoWrenIntR = crate::BitReader;
#[doc = "Field `fifo_wren_int` writer - "]
pub type FifoWrenIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `parity_err_int` reader - "]
pub type ParityErrIntR = crate::BitReader;
#[doc = "Field `parity_err_int` writer - "]
pub type ParityErrIntW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `stop_err_int` reader - "]
pub type StopErrIntR = crate::BitReader;
#[doc = "Field `stop_err_int` writer - "]
pub type StopErrIntW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irda_end_int(&self) -> IrdaEndIntR {
        IrdaEndIntR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irda_right_int(&self) -> IrdaRightIntR {
        IrdaRightIntR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irda_repeat_int(&self) -> IrdaRepeatIntR {
        IrdaRepeatIntR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fifo_wren_int(&self) -> FifoWrenIntR {
        FifoWrenIntR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn parity_err_int(&self) -> ParityErrIntR {
        ParityErrIntR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn stop_err_int(&self) -> StopErrIntR {
        StopErrIntR::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn irda_end_int(&mut self) -> IrdaEndIntW<'_, IrdaIntMaskSpec> {
        IrdaEndIntW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn irda_right_int(&mut self) -> IrdaRightIntW<'_, IrdaIntMaskSpec> {
        IrdaRightIntW::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn irda_repeat_int(&mut self) -> IrdaRepeatIntW<'_, IrdaIntMaskSpec> {
        IrdaRepeatIntW::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fifo_wren_int(&mut self) -> FifoWrenIntW<'_, IrdaIntMaskSpec> {
        FifoWrenIntW::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn parity_err_int(&mut self) -> ParityErrIntW<'_, IrdaIntMaskSpec> {
        ParityErrIntW::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn stop_err_int(&mut self) -> StopErrIntW<'_, IrdaIntMaskSpec> {
        StopErrIntW::new(self, 5)
    }
}
#[doc = "irda_int_mask register\n\nYou can [`read`](crate::Reg::read) this register and get [`irda_int_mask::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irda_int_mask::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrdaIntMaskSpec;
impl crate::RegisterSpec for IrdaIntMaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irda_int_mask::R`](R) reader structure"]
impl crate::Readable for IrdaIntMaskSpec {}
#[doc = "`write(|w| ..)` method takes [`irda_int_mask::W`](W) writer structure"]
impl crate::Writable for IrdaIntMaskSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets irda_int_mask to value 0"]
impl crate::Resettable for IrdaIntMaskSpec {}
