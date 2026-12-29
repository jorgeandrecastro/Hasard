#[doc = "Register `ESC_CONF3` reader"]
pub type R = crate::R<EscConf3Spec>;
#[doc = "Register `ESC_CONF3` writer"]
pub type W = crate::W<EscConf3Spec>;
#[doc = "Field `ESC_SEQ2` reader - a"]
pub type EscSeq2R = crate::FieldReader;
#[doc = "Field `ESC_SEQ2` writer - a"]
pub type EscSeq2W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ESC_SEQ2_CHAR0` reader - a"]
pub type EscSeq2Char0R = crate::FieldReader;
#[doc = "Field `ESC_SEQ2_CHAR0` writer - a"]
pub type EscSeq2Char0W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ESC_SEQ2_CHAR1` reader - a"]
pub type EscSeq2Char1R = crate::FieldReader;
#[doc = "Field `ESC_SEQ2_CHAR1` writer - a"]
pub type EscSeq2Char1W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn esc_seq2(&self) -> EscSeq2R {
        EscSeq2R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn esc_seq2_char0(&self) -> EscSeq2Char0R {
        EscSeq2Char0R::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn esc_seq2_char1(&self) -> EscSeq2Char1R {
        EscSeq2Char1R::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - a"]
    #[inline(always)]
    pub fn esc_seq2(&mut self) -> EscSeq2W<'_, EscConf3Spec> {
        EscSeq2W::new(self, 0)
    }
    #[doc = "Bits 8:15 - a"]
    #[inline(always)]
    pub fn esc_seq2_char0(&mut self) -> EscSeq2Char0W<'_, EscConf3Spec> {
        EscSeq2Char0W::new(self, 8)
    }
    #[doc = "Bits 16:23 - a"]
    #[inline(always)]
    pub fn esc_seq2_char1(&mut self) -> EscSeq2Char1W<'_, EscConf3Spec> {
        EscSeq2Char1W::new(self, 16)
    }
}
#[doc = "a\n\nYou can [`read`](crate::Reg::read) this register and get [`esc_conf3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`esc_conf3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EscConf3Spec;
impl crate::RegisterSpec for EscConf3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`esc_conf3::R`](R) reader structure"]
impl crate::Readable for EscConf3Spec {}
#[doc = "`write(|w| ..)` method takes [`esc_conf3::W`](W) writer structure"]
impl crate::Writable for EscConf3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ESC_CONF3 to value 0x00df_db13"]
impl crate::Resettable for EscConf3Spec {
    const RESET_VALUE: u32 = 0x00df_db13;
}
