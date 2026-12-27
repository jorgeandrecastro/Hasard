#[doc = "Register `efuse_optr` reader"]
pub type R = crate::R<EfuseOptrSpec>;
#[doc = "Register `efuse_optr` writer"]
pub type W = crate::W<EfuseOptrSpec>;
#[doc = "Field `efuse_oper_rd_data` reader - "]
pub type EfuseOperRdDataR = crate::FieldReader;
#[doc = "Field `efuse_oper_rd_data` writer - "]
pub type EfuseOperRdDataW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `efuse_oper_rd_data_valid` reader - "]
pub type EfuseOperRdDataValidR = crate::BitReader;
#[doc = "Field `efuse_oper_rd_data_valid` writer - "]
pub type EfuseOperRdDataValidW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn efuse_oper_rd_data(&self) -> EfuseOperRdDataR {
        EfuseOperRdDataR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn efuse_oper_rd_data_valid(&self) -> EfuseOperRdDataValidR {
        EfuseOperRdDataValidR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn efuse_oper_rd_data(&mut self) -> EfuseOperRdDataW<'_, EfuseOptrSpec> {
        EfuseOperRdDataW::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn efuse_oper_rd_data_valid(&mut self) -> EfuseOperRdDataValidW<'_, EfuseOptrSpec> {
        EfuseOperRdDataValidW::new(self, 8)
    }
}
#[doc = "efuse_optr register\n\nYou can [`read`](crate::Reg::read) this register and get [`efuse_optr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`efuse_optr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EfuseOptrSpec;
impl crate::RegisterSpec for EfuseOptrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`efuse_optr::R`](R) reader structure"]
impl crate::Readable for EfuseOptrSpec {}
#[doc = "`write(|w| ..)` method takes [`efuse_optr::W`](W) writer structure"]
impl crate::Writable for EfuseOptrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets efuse_optr to value 0"]
impl crate::Resettable for EfuseOptrSpec {}
