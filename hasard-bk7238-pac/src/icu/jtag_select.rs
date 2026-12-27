#[doc = "Register `jtag_select` reader"]
pub type R = crate::R<JtagSelectSpec>;
#[doc = "Register `jtag_select` writer"]
pub type W = crate::W<JtagSelectSpec>;
#[doc = "Field `jtag_sel_rd_tl4` reader - "]
pub type JtagSelRdTl4R = crate::BitReader;
#[doc = "Field `jtag_sel_rd_tl4` writer - "]
pub type JtagSelRdTl4W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn jtag_sel_rd_tl4(&self) -> JtagSelRdTl4R {
        JtagSelRdTl4R::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn jtag_sel_rd_tl4(&mut self) -> JtagSelRdTl4W<'_, JtagSelectSpec> {
        JtagSelRdTl4W::new(self, 0)
    }
}
#[doc = "jtag_select register\n\nYou can [`read`](crate::Reg::read) this register and get [`jtag_select::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`jtag_select::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct JtagSelectSpec;
impl crate::RegisterSpec for JtagSelectSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`jtag_select::R`](R) reader structure"]
impl crate::Readable for JtagSelectSpec {}
#[doc = "`write(|w| ..)` method takes [`jtag_select::W`](W) writer structure"]
impl crate::Writable for JtagSelectSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets jtag_select to value 0"]
impl crate::Resettable for JtagSelectSpec {}
