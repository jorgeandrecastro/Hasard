#[doc = "Register `RD_TIM_CONF` reader"]
pub type R = crate::R<RdTimConfSpec>;
#[doc = "Register `RD_TIM_CONF` writer"]
pub type W = crate::W<RdTimConfSpec>;
#[doc = "Field `READ_INIT_NUM` reader - Configures the initial read time of eFuse."]
pub type ReadInitNumR = crate::FieldReader;
#[doc = "Field `READ_INIT_NUM` writer - Configures the initial read time of eFuse."]
pub type ReadInitNumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 24:31 - Configures the initial read time of eFuse."]
    #[inline(always)]
    pub fn read_init_num(&self) -> ReadInitNumR {
        ReadInitNumR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 24:31 - Configures the initial read time of eFuse."]
    #[inline(always)]
    pub fn read_init_num(&mut self) -> ReadInitNumW<'_, RdTimConfSpec> {
        ReadInitNumW::new(self, 24)
    }
}
#[doc = "Configures read timing parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`rd_tim_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rd_tim_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RdTimConfSpec;
impl crate::RegisterSpec for RdTimConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rd_tim_conf::R`](R) reader structure"]
impl crate::Readable for RdTimConfSpec {}
#[doc = "`write(|w| ..)` method takes [`rd_tim_conf::W`](W) writer structure"]
impl crate::Writable for RdTimConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RD_TIM_CONF to value 0x1200_0000"]
impl crate::Resettable for RdTimConfSpec {
    const RESET_VALUE: u32 = 0x1200_0000;
}
