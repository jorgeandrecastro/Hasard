#[doc = "Register `REF_CNT_RST` writer"]
pub type W = crate::W<RefCntRstSpec>;
#[doc = "Field `CH0` writer - reg_ref_cnt_rst_ch0."]
pub type Ch0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH1` writer - reg_ref_cnt_rst_ch1."]
pub type Ch1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH2` writer - reg_ref_cnt_rst_ch2."]
pub type Ch2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CH3` writer - reg_ref_cnt_rst_ch3."]
pub type Ch3W<'a, REG> = crate::BitWriter<'a, REG>;
impl W {
    #[doc = "Bit 0 - reg_ref_cnt_rst_ch0."]
    #[inline(always)]
    pub fn ch0(&mut self) -> Ch0W<'_, RefCntRstSpec> {
        Ch0W::new(self, 0)
    }
    #[doc = "Bit 1 - reg_ref_cnt_rst_ch1."]
    #[inline(always)]
    pub fn ch1(&mut self) -> Ch1W<'_, RefCntRstSpec> {
        Ch1W::new(self, 1)
    }
    #[doc = "Bit 2 - reg_ref_cnt_rst_ch2."]
    #[inline(always)]
    pub fn ch2(&mut self) -> Ch2W<'_, RefCntRstSpec> {
        Ch2W::new(self, 2)
    }
    #[doc = "Bit 3 - reg_ref_cnt_rst_ch3."]
    #[inline(always)]
    pub fn ch3(&mut self) -> Ch3W<'_, RefCntRstSpec> {
        Ch3W::new(self, 3)
    }
}
#[doc = "RMT_REF_CNT_RST_REG.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ref_cnt_rst::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RefCntRstSpec;
impl crate::RegisterSpec for RefCntRstSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`ref_cnt_rst::W`](W) writer structure"]
impl crate::Writable for RefCntRstSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REF_CNT_RST to value 0"]
impl crate::Resettable for RefCntRstSpec {}
