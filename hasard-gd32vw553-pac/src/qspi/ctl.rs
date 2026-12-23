#[doc = "Register `ctl` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `ctl` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Field `qspien` reader - < enable QSPI"]
pub type QspienR = crate::BitReader;
#[doc = "Field `qspien` writer - < enable QSPI"]
pub type QspienW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `abort` reader - < abort request"]
pub type AbortR = crate::BitReader;
#[doc = "Field `abort` writer - < abort request"]
pub type AbortW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `dmaen` reader - < enable DMA"]
pub type DmaenR = crate::BitReader;
#[doc = "Field `dmaen` writer - < enable DMA"]
pub type DmaenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tmouten` reader - < timeout counter enable"]
pub type TmoutenR = crate::BitReader;
#[doc = "Field `tmouten` writer - < timeout counter enable"]
pub type TmoutenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ssample` reader - < sample shift"]
pub type SsampleR = crate::FieldReader;
#[doc = "Field `ssample` writer - < sample shift"]
pub type SsampleW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `sckden` reader - < sck delay enable"]
pub type SckdenR = crate::BitReader;
#[doc = "Field `sckden` writer - < sck delay enable"]
pub type SckdenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ftl` reader - < fifo threshold level"]
pub type FtlR = crate::FieldReader;
#[doc = "Field `ftl` writer - < fifo threshold level"]
pub type FtlW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `sckdvalue` reader - < sck delay value"]
pub type SckdvalueR = crate::FieldReader;
#[doc = "Field `sckdvalue` writer - < sck delay value"]
pub type SckdvalueW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `terrie` reader - < enable transfer error interrupt"]
pub type TerrieR = crate::BitReader;
#[doc = "Field `terrie` writer - < enable transfer error interrupt"]
pub type TerrieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tcie` reader - < enable transfer complete interrupt"]
pub type TcieR = crate::BitReader;
#[doc = "Field `tcie` writer - < enable transfer complete interrupt"]
pub type TcieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ftie` reader - < enable fifo threshold interrupt"]
pub type FtieR = crate::BitReader;
#[doc = "Field `ftie` writer - < enable fifo threshold interrupt"]
pub type FtieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rpmfie` reader - < enable read polling mode match interrupt"]
pub type RpmfieR = crate::BitReader;
#[doc = "Field `rpmfie` writer - < enable read polling mode match interrupt"]
pub type RpmfieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tmoutie` reader - < enable timeout interrupt"]
pub type TmoutieR = crate::BitReader;
#[doc = "Field `tmoutie` writer - < enable timeout interrupt"]
pub type TmoutieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rpms` reader - < read polling mode stop"]
pub type RpmsR = crate::BitReader;
#[doc = "Field `rpms` writer - < read polling mode stop"]
pub type RpmsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rpmm` reader - < read polling match mode"]
pub type RpmmR = crate::BitReader;
#[doc = "Field `rpmm` writer - < read polling match mode"]
pub type RpmmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `psc` reader - < prescaler"]
pub type PscR = crate::FieldReader;
#[doc = "Field `psc` writer - < prescaler"]
pub type PscW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bit 0 - < enable QSPI"]
    #[inline(always)]
    pub fn qspien(&self) -> QspienR {
        QspienR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < abort request"]
    #[inline(always)]
    pub fn abort(&self) -> AbortR {
        AbortR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < enable DMA"]
    #[inline(always)]
    pub fn dmaen(&self) -> DmaenR {
        DmaenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < timeout counter enable"]
    #[inline(always)]
    pub fn tmouten(&self) -> TmoutenR {
        TmoutenR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - < sample shift"]
    #[inline(always)]
    pub fn ssample(&self) -> SsampleR {
        SsampleR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - < sck delay enable"]
    #[inline(always)]
    pub fn sckden(&self) -> SckdenR {
        SckdenR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:11 - < fifo threshold level"]
    #[inline(always)]
    pub fn ftl(&self) -> FtlR {
        FtlR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - < sck delay value"]
    #[inline(always)]
    pub fn sckdvalue(&self) -> SckdvalueR {
        SckdvalueR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16 - < enable transfer error interrupt"]
    #[inline(always)]
    pub fn terrie(&self) -> TerrieR {
        TerrieR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - < enable transfer complete interrupt"]
    #[inline(always)]
    pub fn tcie(&self) -> TcieR {
        TcieR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - < enable fifo threshold interrupt"]
    #[inline(always)]
    pub fn ftie(&self) -> FtieR {
        FtieR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < enable read polling mode match interrupt"]
    #[inline(always)]
    pub fn rpmfie(&self) -> RpmfieR {
        RpmfieR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - < enable timeout interrupt"]
    #[inline(always)]
    pub fn tmoutie(&self) -> TmoutieR {
        TmoutieR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 22 - < read polling mode stop"]
    #[inline(always)]
    pub fn rpms(&self) -> RpmsR {
        RpmsR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - < read polling match mode"]
    #[inline(always)]
    pub fn rpmm(&self) -> RpmmR {
        RpmmR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:31 - < prescaler"]
    #[inline(always)]
    pub fn psc(&self) -> PscR {
        PscR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < enable QSPI"]
    #[inline(always)]
    pub fn qspien(&mut self) -> QspienW<'_, CtlSpec> {
        QspienW::new(self, 0)
    }
    #[doc = "Bit 1 - < abort request"]
    #[inline(always)]
    pub fn abort(&mut self) -> AbortW<'_, CtlSpec> {
        AbortW::new(self, 1)
    }
    #[doc = "Bit 2 - < enable DMA"]
    #[inline(always)]
    pub fn dmaen(&mut self) -> DmaenW<'_, CtlSpec> {
        DmaenW::new(self, 2)
    }
    #[doc = "Bit 3 - < timeout counter enable"]
    #[inline(always)]
    pub fn tmouten(&mut self) -> TmoutenW<'_, CtlSpec> {
        TmoutenW::new(self, 3)
    }
    #[doc = "Bits 4:5 - < sample shift"]
    #[inline(always)]
    pub fn ssample(&mut self) -> SsampleW<'_, CtlSpec> {
        SsampleW::new(self, 4)
    }
    #[doc = "Bit 6 - < sck delay enable"]
    #[inline(always)]
    pub fn sckden(&mut self) -> SckdenW<'_, CtlSpec> {
        SckdenW::new(self, 6)
    }
    #[doc = "Bits 8:11 - < fifo threshold level"]
    #[inline(always)]
    pub fn ftl(&mut self) -> FtlW<'_, CtlSpec> {
        FtlW::new(self, 8)
    }
    #[doc = "Bits 12:15 - < sck delay value"]
    #[inline(always)]
    pub fn sckdvalue(&mut self) -> SckdvalueW<'_, CtlSpec> {
        SckdvalueW::new(self, 12)
    }
    #[doc = "Bit 16 - < enable transfer error interrupt"]
    #[inline(always)]
    pub fn terrie(&mut self) -> TerrieW<'_, CtlSpec> {
        TerrieW::new(self, 16)
    }
    #[doc = "Bit 17 - < enable transfer complete interrupt"]
    #[inline(always)]
    pub fn tcie(&mut self) -> TcieW<'_, CtlSpec> {
        TcieW::new(self, 17)
    }
    #[doc = "Bit 18 - < enable fifo threshold interrupt"]
    #[inline(always)]
    pub fn ftie(&mut self) -> FtieW<'_, CtlSpec> {
        FtieW::new(self, 18)
    }
    #[doc = "Bit 19 - < enable read polling mode match interrupt"]
    #[inline(always)]
    pub fn rpmfie(&mut self) -> RpmfieW<'_, CtlSpec> {
        RpmfieW::new(self, 19)
    }
    #[doc = "Bit 20 - < enable timeout interrupt"]
    #[inline(always)]
    pub fn tmoutie(&mut self) -> TmoutieW<'_, CtlSpec> {
        TmoutieW::new(self, 20)
    }
    #[doc = "Bit 22 - < read polling mode stop"]
    #[inline(always)]
    pub fn rpms(&mut self) -> RpmsW<'_, CtlSpec> {
        RpmsW::new(self, 22)
    }
    #[doc = "Bit 23 - < read polling match mode"]
    #[inline(always)]
    pub fn rpmm(&mut self) -> RpmmW<'_, CtlSpec> {
        RpmmW::new(self, 23)
    }
    #[doc = "Bits 24:31 - < prescaler"]
    #[inline(always)]
    pub fn psc(&mut self) -> PscW<'_, CtlSpec> {
        PscW::new(self, 24)
    }
}
#[doc = "< QSPI control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ctl to value 0"]
impl crate::Resettable for CtlSpec {}
