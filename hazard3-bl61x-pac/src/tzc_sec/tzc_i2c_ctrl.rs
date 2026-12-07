#[doc = "Register `tzc_i2c_ctrl` reader"]
pub type R = crate::R<TzcI2cCtrlSpec>;
#[doc = "Register `tzc_i2c_ctrl` writer"]
pub type W = crate::W<TzcI2cCtrlSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "tzc_i2c_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`tzc_i2c_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tzc_i2c_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TzcI2cCtrlSpec;
impl crate::RegisterSpec for TzcI2cCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tzc_i2c_ctrl::R`](R) reader structure"]
impl crate::Readable for TzcI2cCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`tzc_i2c_ctrl::W`](W) writer structure"]
impl crate::Writable for TzcI2cCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tzc_i2c_ctrl to value 0"]
impl crate::Resettable for TzcI2cCtrlSpec {}
