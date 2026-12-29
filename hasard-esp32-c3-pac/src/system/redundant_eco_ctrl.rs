#[doc = "Register `REDUNDANT_ECO_CTRL` reader"]
pub type R = crate::R<RedundantEcoCtrlSpec>;
#[doc = "Register `REDUNDANT_ECO_CTRL` writer"]
pub type W = crate::W<RedundantEcoCtrlSpec>;
#[doc = "Field `REDUNDANT_ECO_DRIVE` reader - reg_redundant_eco_drive"]
pub type RedundantEcoDriveR = crate::BitReader;
#[doc = "Field `REDUNDANT_ECO_DRIVE` writer - reg_redundant_eco_drive"]
pub type RedundantEcoDriveW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `REDUNDANT_ECO_RESULT` reader - reg_redundant_eco_result"]
pub type RedundantEcoResultR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - reg_redundant_eco_drive"]
    #[inline(always)]
    pub fn redundant_eco_drive(&self) -> RedundantEcoDriveR {
        RedundantEcoDriveR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_redundant_eco_result"]
    #[inline(always)]
    pub fn redundant_eco_result(&self) -> RedundantEcoResultR {
        RedundantEcoResultR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - reg_redundant_eco_drive"]
    #[inline(always)]
    pub fn redundant_eco_drive(&mut self) -> RedundantEcoDriveW<'_, RedundantEcoCtrlSpec> {
        RedundantEcoDriveW::new(self, 0)
    }
}
#[doc = "eco register\n\nYou can [`read`](crate::Reg::read) this register and get [`redundant_eco_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`redundant_eco_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RedundantEcoCtrlSpec;
impl crate::RegisterSpec for RedundantEcoCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`redundant_eco_ctrl::R`](R) reader structure"]
impl crate::Readable for RedundantEcoCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`redundant_eco_ctrl::W`](W) writer structure"]
impl crate::Writable for RedundantEcoCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets REDUNDANT_ECO_CTRL to value 0"]
impl crate::Resettable for RedundantEcoCtrlSpec {}
