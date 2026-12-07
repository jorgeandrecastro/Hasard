#[doc = "Register `dbi_cfg0` reader"]
pub type R = crate::R<DbiCfg0Spec>;
#[doc = "Register `dbi_cfg0` writer"]
pub type W = crate::W<DbiCfg0Spec>;
#[doc = "Field `dbi_clk_div` reader - "]
pub type DbiClkDivR = crate::FieldReader;
#[doc = "Field `dbi_clk_div` writer - "]
pub type DbiClkDivW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dbi_clk_en` reader - "]
pub type DbiClkEnR = crate::BitReader;
#[doc = "Field `dbi_clk_en` writer - "]
pub type DbiClkEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dbi_clk_sel` reader - "]
pub type DbiClkSelR = crate::BitReader;
#[doc = "Field `dbi_clk_sel` writer - "]
pub type DbiClkSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn dbi_clk_div(&self) -> DbiClkDivR {
        DbiClkDivR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn dbi_clk_en(&self) -> DbiClkEnR {
        DbiClkEnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn dbi_clk_sel(&self) -> DbiClkSelR {
        DbiClkSelR::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn dbi_clk_div(&mut self) -> DbiClkDivW<'_, DbiCfg0Spec> {
        DbiClkDivW::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn dbi_clk_en(&mut self) -> DbiClkEnW<'_, DbiCfg0Spec> {
        DbiClkEnW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn dbi_clk_sel(&mut self) -> DbiClkSelW<'_, DbiCfg0Spec> {
        DbiClkSelW::new(self, 9)
    }
}
#[doc = "dbi_cfg0 register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbi_cfg0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbi_cfg0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbiCfg0Spec;
impl crate::RegisterSpec for DbiCfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbi_cfg0::R`](R) reader structure"]
impl crate::Readable for DbiCfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`dbi_cfg0::W`](W) writer structure"]
impl crate::Writable for DbiCfg0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets dbi_cfg0 to value 0x0103"]
impl crate::Resettable for DbiCfg0Spec {
    const RESET_VALUE: u32 = 0x0103;
}
