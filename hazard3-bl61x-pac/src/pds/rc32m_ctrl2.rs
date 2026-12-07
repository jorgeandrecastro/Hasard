#[doc = "Register `rc32m_ctrl2` reader"]
pub type R = crate::R<Rc32mCtrl2Spec>;
#[doc = "Register `rc32m_ctrl2` writer"]
pub type W = crate::W<Rc32mCtrl2Spec>;
#[doc = "Field `rc32m_code_fr_ext2` reader - "]
pub type Rc32mCodeFrExt2R = crate::FieldReader;
#[doc = "Field `rc32m_code_fr_ext2` writer - "]
pub type Rc32mCodeFrExt2W<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `rc32m_ext_code_sel` reader - "]
pub type Rc32mExtCodeSelR = crate::BitReader;
#[doc = "Field `rc32m_ext_code_sel` writer - "]
pub type Rc32mExtCodeSelW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 22:29"]
    #[inline(always)]
    pub fn rc32m_code_fr_ext2(&self) -> Rc32mCodeFrExt2R {
        Rc32mCodeFrExt2R::new(((self.bits >> 22) & 0xff) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rc32m_ext_code_sel(&self) -> Rc32mExtCodeSelR {
        Rc32mExtCodeSelR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 22:29"]
    #[inline(always)]
    pub fn rc32m_code_fr_ext2(&mut self) -> Rc32mCodeFrExt2W<'_, Rc32mCtrl2Spec> {
        Rc32mCodeFrExt2W::new(self, 22)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn rc32m_ext_code_sel(&mut self) -> Rc32mExtCodeSelW<'_, Rc32mCtrl2Spec> {
        Rc32mExtCodeSelW::new(self, 31)
    }
}
#[doc = "rc32m_ctrl2 register\n\nYou can [`read`](crate::Reg::read) this register and get [`rc32m_ctrl2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`rc32m_ctrl2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Rc32mCtrl2Spec;
impl crate::RegisterSpec for Rc32mCtrl2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rc32m_ctrl2::R`](R) reader structure"]
impl crate::Readable for Rc32mCtrl2Spec {}
#[doc = "`write(|w| ..)` method takes [`rc32m_ctrl2::W`](W) writer structure"]
impl crate::Writable for Rc32mCtrl2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets rc32m_ctrl2 to value 0x1800_0000"]
impl crate::Resettable for Rc32mCtrl2Spec {
    const RESET_VALUE: u32 = 0x1800_0000;
}
