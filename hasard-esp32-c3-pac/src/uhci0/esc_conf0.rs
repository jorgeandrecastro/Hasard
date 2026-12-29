#[doc = "Register `ESC_CONF0` reader"]
pub type R = crate::R<EscConf0Spec>;
#[doc = "Register `ESC_CONF0` writer"]
pub type W = crate::W<EscConf0Spec>;
#[doc = "Field `SEPER_CHAR` reader - a"]
pub type SeperCharR = crate::FieldReader;
#[doc = "Field `SEPER_CHAR` writer - a"]
pub type SeperCharW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SEPER_ESC_CHAR0` reader - a"]
pub type SeperEscChar0R = crate::FieldReader;
#[doc = "Field `SEPER_ESC_CHAR0` writer - a"]
pub type SeperEscChar0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `SEPER_ESC_CHAR1` reader - a"]
pub type SeperEscChar1R = crate::FieldReader;
#[doc = "Field `SEPER_ESC_CHAR1` writer - a"]
pub type SeperEscChar1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn seper_char(&self) -> SeperCharR {
        SeperCharR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn seper_esc_char0(&self) -> SeperEscChar0R {
        SeperEscChar0R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn seper_esc_char1(&self) -> SeperEscChar1R {
        SeperEscChar1R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn seper_char(&mut self) -> SeperCharW<'_, EscConf0Spec> {
        SeperCharW::new(self, 0)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn seper_esc_char0(&mut self) -> SeperEscChar0W<'_, EscConf0Spec> {
        SeperEscChar0W::new(self, 8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn seper_esc_char1(&mut self) -> SeperEscChar1W<'_, EscConf0Spec> {
        SeperEscChar1W::new(self, 16)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EscConf0Spec;
impl crate::RegisterSpec for EscConf0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`esc_conf0::R`](R) reader structure"]
impl crate::Readable for EscConf0Spec {}
#[doc = "`write(|w| ..)` method takes [`esc_conf0::W`](W) writer structure"]
impl crate::Writable for EscConf0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ESC_CONF0 to value 0x00dc_dbc0"]
impl crate::Resettable for EscConf0Spec {
    const RESET_VALUE: u32 = 0x00dc_dbc0;
}
