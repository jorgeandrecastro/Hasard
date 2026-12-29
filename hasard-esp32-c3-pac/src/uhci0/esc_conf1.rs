#[doc = "Register `ESC_CONF1` reader"]
pub type R = crate::R<EscConf1Spec>;
#[doc = "Register `ESC_CONF1` writer"]
pub type W = crate::W<EscConf1Spec>;
#[doc = "Field `ESC_SEQ0` reader - a"]
pub type EscSeq0R = crate::FieldReader;
#[doc = "Field `ESC_SEQ0` writer - a"]
pub type EscSeq0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ESC_SEQ0_CHAR0` reader - a"]
pub type EscSeq0Char0R = crate::FieldReader;
#[doc = "Field `ESC_SEQ0_CHAR0` writer - a"]
pub type EscSeq0Char0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ESC_SEQ0_CHAR1` reader - a"]
pub type EscSeq0Char1R = crate::FieldReader;
#[doc = "Field `ESC_SEQ0_CHAR1` writer - a"]
pub type EscSeq0Char1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn esc_seq0(&self) -> EscSeq0R {
        EscSeq0R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn esc_seq0_char0(&self) -> EscSeq0Char0R {
        EscSeq0Char0R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn esc_seq0_char1(&self) -> EscSeq0Char1R {
        EscSeq0Char1R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn esc_seq0(&mut self) -> EscSeq0W<'_, EscConf1Spec> {
        EscSeq0W::new(self, 0)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn esc_seq0_char0(&mut self) -> EscSeq0Char0W<'_, EscConf1Spec> {
        EscSeq0Char0W::new(self, 8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn esc_seq0_char1(&mut self) -> EscSeq0Char1W<'_, EscConf1Spec> {
        EscSeq0Char1W::new(self, 16)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EscConf1Spec;
impl crate::RegisterSpec for EscConf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`esc_conf1::R`](R) reader structure"]
impl crate::Readable for EscConf1Spec {}
#[doc = "`write(|w| ..)` method takes [`esc_conf1::W`](W) writer structure"]
impl crate::Writable for EscConf1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ESC_CONF1 to value 0x00dd_dbdb"]
impl crate::Resettable for EscConf1Spec {
    const RESET_VALUE: u32 = 0x00dd_dbdb;
}
