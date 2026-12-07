#[doc = "Register `gpio_cfg128` reader"]
pub type R = crate::R<GpioCfg128Spec>;
#[doc = "Register `gpio_cfg128` writer"]
pub type W = crate::W<GpioCfg128Spec>;
#[doc = "Field `reg2_gpio_0_i` reader - "]
pub type Reg2Gpio0IR = crate::BitReader;
#[doc = "Field `reg2_gpio_1_i` reader - "]
pub type Reg2Gpio1IR = crate::BitReader;
#[doc = "Field `reg2_gpio_2_i` reader - "]
pub type Reg2Gpio2IR = crate::BitReader;
#[doc = "Field `reg2_gpio_3_i` reader - "]
pub type Reg2Gpio3IR = crate::BitReader;
#[doc = "Field `reg2_gpio_4_i` reader - "]
pub type Reg2Gpio4IR = crate::BitReader;
#[doc = "Field `reg2_gpio_5_i` reader - "]
pub type Reg2Gpio5IR = crate::BitReader;
#[doc = "Field `reg2_gpio_6_i` reader - "]
pub type Reg2Gpio6IR = crate::BitReader;
#[doc = "Field `reg2_gpio_7_i` reader - "]
pub type Reg2Gpio7IR = crate::BitReader;
#[doc = "Field `reg2_gpio_8_i` reader - "]
pub type Reg2Gpio8IR = crate::BitReader;
#[doc = "Field `reg2_gpio_9_i` reader - "]
pub type Reg2Gpio9IR = crate::BitReader;
#[doc = "Field `reg2_gpio_10_i` reader - "]
pub type Reg2Gpio10IR = crate::BitReader;
#[doc = "Field `reg2_gpio_11_i` reader - "]
pub type Reg2Gpio11IR = crate::BitReader;
#[doc = "Field `reg2_gpio_12_i` reader - "]
pub type Reg2Gpio12IR = crate::BitReader;
#[doc = "Field `reg2_gpio_13_i` reader - "]
pub type Reg2Gpio13IR = crate::BitReader;
#[doc = "Field `reg2_gpio_14_i` reader - "]
pub type Reg2Gpio14IR = crate::BitReader;
#[doc = "Field `reg2_gpio_15_i` reader - "]
pub type Reg2Gpio15IR = crate::BitReader;
#[doc = "Field `reg2_gpio_16_i` reader - "]
pub type Reg2Gpio16IR = crate::BitReader;
#[doc = "Field `reg2_gpio_17_i` reader - "]
pub type Reg2Gpio17IR = crate::BitReader;
#[doc = "Field `reg2_gpio_18_i` reader - "]
pub type Reg2Gpio18IR = crate::BitReader;
#[doc = "Field `reg2_gpio_19_i` reader - "]
pub type Reg2Gpio19IR = crate::BitReader;
#[doc = "Field `reg2_gpio_20_i` reader - "]
pub type Reg2Gpio20IR = crate::BitReader;
#[doc = "Field `reg2_gpio_21_i` reader - "]
pub type Reg2Gpio21IR = crate::BitReader;
#[doc = "Field `reg2_gpio_22_i` reader - "]
pub type Reg2Gpio22IR = crate::BitReader;
#[doc = "Field `reg2_gpio_23_i` reader - "]
pub type Reg2Gpio23IR = crate::BitReader;
#[doc = "Field `reg2_gpio_24_i` reader - "]
pub type Reg2Gpio24IR = crate::BitReader;
#[doc = "Field `reg2_gpio_25_i` reader - "]
pub type Reg2Gpio25IR = crate::BitReader;
#[doc = "Field `reg2_gpio_26_i` reader - "]
pub type Reg2Gpio26IR = crate::BitReader;
#[doc = "Field `reg2_gpio_27_i` reader - "]
pub type Reg2Gpio27IR = crate::BitReader;
#[doc = "Field `reg2_gpio_28_i` reader - "]
pub type Reg2Gpio28IR = crate::BitReader;
#[doc = "Field `reg2_gpio_29_i` reader - "]
pub type Reg2Gpio29IR = crate::BitReader;
#[doc = "Field `reg2_gpio_30_i` reader - "]
pub type Reg2Gpio30IR = crate::BitReader;
#[doc = "Field `reg2_gpio_31_i` reader - "]
pub type Reg2Gpio31IR = crate::BitReader;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn reg2_gpio_0_i(&self) -> Reg2Gpio0IR {
        Reg2Gpio0IR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn reg2_gpio_1_i(&self) -> Reg2Gpio1IR {
        Reg2Gpio1IR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn reg2_gpio_2_i(&self) -> Reg2Gpio2IR {
        Reg2Gpio2IR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn reg2_gpio_3_i(&self) -> Reg2Gpio3IR {
        Reg2Gpio3IR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn reg2_gpio_4_i(&self) -> Reg2Gpio4IR {
        Reg2Gpio4IR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn reg2_gpio_5_i(&self) -> Reg2Gpio5IR {
        Reg2Gpio5IR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn reg2_gpio_6_i(&self) -> Reg2Gpio6IR {
        Reg2Gpio6IR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn reg2_gpio_7_i(&self) -> Reg2Gpio7IR {
        Reg2Gpio7IR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn reg2_gpio_8_i(&self) -> Reg2Gpio8IR {
        Reg2Gpio8IR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn reg2_gpio_9_i(&self) -> Reg2Gpio9IR {
        Reg2Gpio9IR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn reg2_gpio_10_i(&self) -> Reg2Gpio10IR {
        Reg2Gpio10IR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn reg2_gpio_11_i(&self) -> Reg2Gpio11IR {
        Reg2Gpio11IR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn reg2_gpio_12_i(&self) -> Reg2Gpio12IR {
        Reg2Gpio12IR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn reg2_gpio_13_i(&self) -> Reg2Gpio13IR {
        Reg2Gpio13IR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn reg2_gpio_14_i(&self) -> Reg2Gpio14IR {
        Reg2Gpio14IR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn reg2_gpio_15_i(&self) -> Reg2Gpio15IR {
        Reg2Gpio15IR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn reg2_gpio_16_i(&self) -> Reg2Gpio16IR {
        Reg2Gpio16IR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn reg2_gpio_17_i(&self) -> Reg2Gpio17IR {
        Reg2Gpio17IR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn reg2_gpio_18_i(&self) -> Reg2Gpio18IR {
        Reg2Gpio18IR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn reg2_gpio_19_i(&self) -> Reg2Gpio19IR {
        Reg2Gpio19IR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn reg2_gpio_20_i(&self) -> Reg2Gpio20IR {
        Reg2Gpio20IR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn reg2_gpio_21_i(&self) -> Reg2Gpio21IR {
        Reg2Gpio21IR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn reg2_gpio_22_i(&self) -> Reg2Gpio22IR {
        Reg2Gpio22IR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn reg2_gpio_23_i(&self) -> Reg2Gpio23IR {
        Reg2Gpio23IR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn reg2_gpio_24_i(&self) -> Reg2Gpio24IR {
        Reg2Gpio24IR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn reg2_gpio_25_i(&self) -> Reg2Gpio25IR {
        Reg2Gpio25IR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn reg2_gpio_26_i(&self) -> Reg2Gpio26IR {
        Reg2Gpio26IR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn reg2_gpio_27_i(&self) -> Reg2Gpio27IR {
        Reg2Gpio27IR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn reg2_gpio_28_i(&self) -> Reg2Gpio28IR {
        Reg2Gpio28IR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn reg2_gpio_29_i(&self) -> Reg2Gpio29IR {
        Reg2Gpio29IR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn reg2_gpio_30_i(&self) -> Reg2Gpio30IR {
        Reg2Gpio30IR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn reg2_gpio_31_i(&self) -> Reg2Gpio31IR {
        Reg2Gpio31IR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {}
#[doc = "gpio_cfg128 register\n\nYou can [`read`](crate::Reg::read) this register and get [`gpio_cfg128::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gpio_cfg128::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct GpioCfg128Spec;
impl crate::RegisterSpec for GpioCfg128Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gpio_cfg128::R`](R) reader structure"]
impl crate::Readable for GpioCfg128Spec {}
#[doc = "`write(|w| ..)` method takes [`gpio_cfg128::W`](W) writer structure"]
impl crate::Writable for GpioCfg128Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets gpio_cfg128 to value 0"]
impl crate::Resettable for GpioCfg128Spec {}
