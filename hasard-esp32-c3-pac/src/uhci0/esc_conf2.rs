#[doc = "Register `ESC_CONF2` reader"]
pub type R = crate::R<EscConf2Spec>;
#[doc = "Register `ESC_CONF2` writer"]
pub type W = crate::W<EscConf2Spec>;
#[doc = "Field `ESC_SEQ1` reader - a"]
pub type EscSeq1R = crate::FieldReader;
#[doc = "Field `ESC_SEQ1` writer - a"]
pub type EscSeq1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ESC_SEQ1_CHAR0` reader - a"]
pub type EscSeq1Char0R = crate::FieldReader;
#[doc = "Field `ESC_SEQ1_CHAR0` writer - a"]
pub type EscSeq1Char0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ESC_SEQ1_CHAR1` reader - a"]
pub type EscSeq1Char1R = crate::FieldReader;
#[doc = "Field `ESC_SEQ1_CHAR1` writer - a"]
pub type EscSeq1Char1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn esc_seq1(&self) -> EscSeq1R {
        EscSeq1R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn esc_seq1_char0(&self) -> EscSeq1Char0R {
        EscSeq1Char0R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn esc_seq1_char1(&self) -> EscSeq1Char1R {
        EscSeq1Char1R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn esc_seq1(&mut self) -> EscSeq1W<'_, EscConf2Spec> {
        EscSeq1W::new(self, 0)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn esc_seq1_char0(&mut self) -> EscSeq1Char0W<'_, EscConf2Spec> {
        EscSeq1Char0W::new(self, 8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn esc_seq1_char1(&mut self) -> EscSeq1Char1W<'_, EscConf2Spec> {
        EscSeq1Char1W::new(self, 16)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EscConf2Spec;
impl crate::RegisterSpec for EscConf2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`esc_conf2::R`](R) reader structure"]
impl crate::Readable for EscConf2Spec {}
#[doc = "`write(|w| ..)` method takes [`esc_conf2::W`](W) writer structure"]
impl crate::Writable for EscConf2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ESC_CONF2 to value 0x00de_db11"]
impl crate::Resettable for EscConf2Spec {
    const RESET_VALUE: u32 = 0x00de_db11;
}
