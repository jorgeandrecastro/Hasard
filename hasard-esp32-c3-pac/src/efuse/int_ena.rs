#[doc = "Register `INT_ENA` reader"]
pub type R = crate::R<IntEnaSpec>;
#[doc = "Register `INT_ENA` writer"]
pub type W = crate::W<IntEnaSpec>;
#[doc = "Field `READ_DONE_INT_ENA` reader - The enable signal for read_done interrupt."]
pub type ReadDoneIntEnaR = crate::BitReader;
#[doc = "Field `READ_DONE_INT_ENA` writer - The enable signal for read_done interrupt."]
pub type ReadDoneIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PGM_DONE_INT_ENA` reader - The enable signal for pgm_done interrupt."]
pub type PgmDoneIntEnaR = crate::BitReader;
#[doc = "Field `PGM_DONE_INT_ENA` writer - The enable signal for pgm_done interrupt."]
pub type PgmDoneIntEnaW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - The enable signal for read_done interrupt."]
    #[inline(always)]
    pub fn read_done_int_ena(&self) -> ReadDoneIntEnaR {
        ReadDoneIntEnaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The enable signal for pgm_done interrupt."]
    #[inline(always)]
    pub fn pgm_done_int_ena(&self) -> PgmDoneIntEnaR {
        PgmDoneIntEnaR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The enable signal for read_done interrupt."]
    #[inline(always)]
    pub fn read_done_int_ena(&mut self) -> ReadDoneIntEnaW<'_, IntEnaSpec> {
        ReadDoneIntEnaW::new(self, 0)
    }
    #[doc = "Bit 1 - The enable signal for pgm_done interrupt."]
    #[inline(always)]
    pub fn pgm_done_int_ena(&mut self) -> PgmDoneIntEnaW<'_, IntEnaSpec> {
        PgmDoneIntEnaW::new(self, 1)
    }
}
#[doc = "eFuse interrupt enable register.\n\nYou can [`read`](crate::Reg::read) this register and get [`int_ena::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`int_ena::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntEnaSpec;
impl crate::RegisterSpec for IntEnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`int_ena::R`](R) reader structure"]
impl crate::Readable for IntEnaSpec {}
#[doc = "`write(|w| ..)` method takes [`int_ena::W`](W) writer structure"]
impl crate::Writable for IntEnaSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INT_ENA to value 0"]
impl crate::Resettable for IntEnaSpec {}
