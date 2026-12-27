#[doc = "Register `timer0_2_read_ctl` reader"]
pub type R = crate::R<Timer0_2ReadCtlSpec>;
#[doc = "Register `timer0_2_read_ctl` writer"]
pub type W = crate::W<Timer0_2ReadCtlSpec>;
#[doc = "Field `timer0_2_read_op_bit` reader - "]
pub type Timer0_2ReadOpBitR = crate::BitReader;
#[doc = "Field `timer0_2_read_op_bit` writer - "]
pub type Timer0_2ReadOpBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `timer0_2_read_index` reader - "]
pub type Timer0_2ReadIndexR = crate::FieldReader;
#[doc = "Field `timer0_2_read_index` writer - "]
pub type Timer0_2ReadIndexW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer0_2_read_op_bit(&self) -> Timer0_2ReadOpBitR {
        Timer0_2ReadOpBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn timer0_2_read_index(&self) -> Timer0_2ReadIndexR {
        Timer0_2ReadIndexR::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn timer0_2_read_op_bit(&mut self) -> Timer0_2ReadOpBitW<'_, Timer0_2ReadCtlSpec> {
        Timer0_2ReadOpBitW::new(self, 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn timer0_2_read_index(&mut self) -> Timer0_2ReadIndexW<'_, Timer0_2ReadCtlSpec> {
        Timer0_2ReadIndexW::new(self, 2)
    }
}
#[doc = "timer0_2_read_ctl register\n\nYou can [`read`](crate::Reg::read) this register and get [`timer0_2_read_ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`timer0_2_read_ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Timer0_2ReadCtlSpec;
impl crate::RegisterSpec for Timer0_2ReadCtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timer0_2_read_ctl::R`](R) reader structure"]
impl crate::Readable for Timer0_2ReadCtlSpec {}
#[doc = "`write(|w| ..)` method takes [`timer0_2_read_ctl::W`](W) writer structure"]
impl crate::Writable for Timer0_2ReadCtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets timer0_2_read_ctl to value 0"]
impl crate::Resettable for Timer0_2ReadCtlSpec {}
