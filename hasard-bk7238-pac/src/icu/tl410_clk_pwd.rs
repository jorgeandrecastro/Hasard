#[doc = "Register `tl410_clk_pwd` reader"]
pub type R = crate::R<Tl410ClkPwdSpec>;
#[doc = "Register `tl410_clk_pwd` writer"]
pub type W = crate::W<Tl410ClkPwdSpec>;
#[doc = "Field `tl410_clk_pwd_bit` reader - "]
pub type Tl410ClkPwdBitR = crate::BitReader;
#[doc = "Field `tl410_clk_pwd_bit` writer - "]
pub type Tl410ClkPwdBitW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ble_clk_pwd_bit` reader - "]
pub type BleClkPwdBitR = crate::BitReader;
#[doc = "Field `ble_clk_pwd_bit` writer - "]
pub type BleClkPwdBitW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tl410_clk_pwd_bit(&self) -> Tl410ClkPwdBitR {
        Tl410ClkPwdBitR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ble_clk_pwd_bit(&self) -> BleClkPwdBitR {
        BleClkPwdBitR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn tl410_clk_pwd_bit(&mut self) -> Tl410ClkPwdBitW<'_, Tl410ClkPwdSpec> {
        Tl410ClkPwdBitW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn ble_clk_pwd_bit(&mut self) -> BleClkPwdBitW<'_, Tl410ClkPwdSpec> {
        BleClkPwdBitW::new(self, 1)
    }
}
#[doc = "tl410_clk_pwd register\n\nYou can [`read`](crate::Reg::read) this register and get [`tl410_clk_pwd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tl410_clk_pwd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Tl410ClkPwdSpec;
impl crate::RegisterSpec for Tl410ClkPwdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tl410_clk_pwd::R`](R) reader structure"]
impl crate::Readable for Tl410ClkPwdSpec {}
#[doc = "`write(|w| ..)` method takes [`tl410_clk_pwd::W`](W) writer structure"]
impl crate::Writable for Tl410ClkPwdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets tl410_clk_pwd to value 0"]
impl crate::Resettable for Tl410ClkPwdSpec {}
