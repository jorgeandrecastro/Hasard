#[doc = "Register `tzc_xram_tzsrg_ctrl` reader"]
pub type R = crate::R<TzcXramTzsrgCtrlSpec>;
#[doc = "Register `tzc_xram_tzsrg_ctrl` writer"]
pub type W = crate::W<TzcXramTzsrgCtrlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_xram_tzsrg_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_xram_tzsrg_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_xram_tzsrg_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcXramTzsrgCtrlSpec;
impl crate::RegisterSpec for TzcXramTzsrgCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_xram_tzsrg_ctrl::R`](R) reader structure"]
impl crate::Readable for TzcXramTzsrgCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_xram_tzsrg_ctrl::W`](W) writer structure"]
impl crate::Writable for TzcXramTzsrgCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_xram_tzsrg_ctrl to value 0"]
impl crate::Resettable for TzcXramTzsrgCtrlSpec {}
