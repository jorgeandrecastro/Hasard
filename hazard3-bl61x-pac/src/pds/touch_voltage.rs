#[doc = "Register `touch_voltage[%s]` reader"]
pub type R = crate::R<TouchVoltageSpec>;
#[doc = "Register `touch_voltage[%s]` writer"]
pub type W = crate::W<TouchVoltageSpec>;
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.bits())
    }
}
impl W {}
#[doc = "??\n\nYou can [`read`](crate::Reg::read) this register and get [`touch_voltage::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`touch_voltage::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TouchVoltageSpec;
impl crate::RegisterSpec for TouchVoltageSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`touch_voltage::R`](R) reader structure"]
impl crate::Readable for TouchVoltageSpec {}
#[doc = "`write(|w| ..)` method takes [`touch_voltage::W`](W) writer structure"]
impl crate::Writable for TouchVoltageSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets touch_voltage[%s] to value 0"]
impl crate::Resettable for TouchVoltageSpec {}
