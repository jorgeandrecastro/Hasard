#[doc = "Register `efuse_ctrl` reader"]
pub type R = crate::R<EfuseCtrlSpec>;
#[doc = "Register `efuse_ctrl` writer"]
pub type W = crate::W<EfuseCtrlSpec>;
#[doc = "Field `efuse_oper_en` reader - "]
pub type EfuseOperEnR = crate::BitReader;
#[doc = "Field `efuse_oper_en` writer - "]
pub type EfuseOperEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efuse_oper_dir` reader - "]
pub type EfuseOperDirR = crate::BitReader;
#[doc = "Field `efuse_oper_dir` writer - "]
pub type EfuseOperDirW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `efuse_oper_addr` reader - "]
pub type EfuseOperAddrR = crate::FieldReader;
#[doc = "Field `efuse_oper_addr` writer - "]
pub type EfuseOperAddrW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `efuse_oper_wr_data` reader - "]
pub type EfuseOperWrDataR = crate::FieldReader;
#[doc = "Field `efuse_oper_wr_data` writer - "]
pub type EfuseOperWrDataW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn efuse_oper_en(&self) -> EfuseOperEnR {
        EfuseOperEnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn efuse_oper_dir(&self) -> EfuseOperDirR {
        EfuseOperDirR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn efuse_oper_addr(&self) -> EfuseOperAddrR {
        EfuseOperAddrR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn efuse_oper_wr_data(&self) -> EfuseOperWrDataR {
        EfuseOperWrDataR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn efuse_oper_en(&mut self) -> EfuseOperEnW<'_, EfuseCtrlSpec> {
        EfuseOperEnW::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn efuse_oper_dir(&mut self) -> EfuseOperDirW<'_, EfuseCtrlSpec> {
        EfuseOperDirW::new(self, 1)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn efuse_oper_addr(&mut self) -> EfuseOperAddrW<'_, EfuseCtrlSpec> {
        EfuseOperAddrW::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn efuse_oper_wr_data(&mut self) -> EfuseOperWrDataW<'_, EfuseCtrlSpec> {
        EfuseOperWrDataW::new(self, 16)
    }
}
#[doc = "efuse_ctrl register\n\nYou can [`read`](crate::Reg::read) this register and get [`efuse_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`efuse_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EfuseCtrlSpec;
impl crate::RegisterSpec for EfuseCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`efuse_ctrl::R`](R) reader structure"]
impl crate::Readable for EfuseCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`efuse_ctrl::W`](W) writer structure"]
impl crate::Writable for EfuseCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets efuse_ctrl to value 0"]
impl crate::Resettable for EfuseCtrlSpec {}
