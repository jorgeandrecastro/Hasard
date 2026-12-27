#[doc = "Register `timer3_5_read_ctl` reader"]
pub type R = crate::R<Timer3_5ReadCtlSpec>;
#[doc = "Register `timer3_5_read_ctl` writer"]
pub type W = crate::W<Timer3_5ReadCtlSpec>;
#[doc = "Field `timer3_5_read_op_bit` reader - "]
pub type Timer3_5ReadOpBitR = crate::BitReader;
#[doc = "Field `timer3_5_read_op_bit` writer - "]
pub type Timer3_5ReadOpBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer3_5_read_index` reader - "]
pub type Timer3_5ReadIndexR = crate::FieldReader;
#[doc = "Field `timer3_5_read_index` writer - "]
pub type Timer3_5ReadIndexW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer3_5_read_op_bit(&self) -> Timer3_5ReadOpBitR {
        Timer3_5ReadOpBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn timer3_5_read_index(&self) -> Timer3_5ReadIndexR {
        Timer3_5ReadIndexR::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer3_5_read_op_bit(&mut self) -> Timer3_5ReadOpBitW<'_, Timer3_5ReadCtlSpec> {
        Timer3_5ReadOpBitW::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn timer3_5_read_index(&mut self) -> Timer3_5ReadIndexW<'_, Timer3_5ReadCtlSpec> {
        Timer3_5ReadIndexW::new(self, 2)
    }
}
#[doc = "timer3_5_read_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer3_5_read_ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer3_5_read_ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer3_5ReadCtlSpec;
impl crate::RegisterSpec for Timer3_5ReadCtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer3_5_read_ctl::R`](R) reader structure"]
impl crate::Readable for Timer3_5ReadCtlSpec {}
#[doc = "`write(|w| ..)` method takes [`timer3_5_read_ctl::W`](W) writer structure"]
impl crate::Writable for Timer3_5ReadCtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer3_5_read_ctl to value 0"]
impl crate::Resettable for Timer3_5ReadCtlSpec {}
