#[doc = "Register `ch7ctl` reader"]
pub type R = crate::R<Ch7ctlSpec>;
#[doc = "Register `ch7ctl` writer"]
pub type W = crate::W<Ch7ctlSpec>;
#[doc = "Field `chen` reader - < channel x enable"]
pub type ChenR = crate::BitReader;
#[doc = "Field `chen` writer - < channel x enable"]
pub type ChenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `sdeie` reader - < enable bit for channel x single data mode exception interrupt"]
pub type SdeieR = crate::BitReader;
#[doc = "Field `sdeie` writer - < enable bit for channel x single data mode exception interrupt"]
pub type SdeieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `taeie` reader - < enable bit for channel x transfer access error interrupt"]
pub type TaeieR = crate::BitReader;
#[doc = "Field `taeie` writer - < enable bit for channel x transfer access error interrupt"]
pub type TaeieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `htfie` reader - < enable bit for channel x half transfer finish interrupt"]
pub type HtfieR = crate::BitReader;
#[doc = "Field `htfie` writer - < enable bit for channel x half transfer finish interrupt"]
pub type HtfieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ftfie` reader - < enable bit for channel x full transfer finish interrupt"]
pub type FtfieR = crate::BitReader;
#[doc = "Field `ftfie` writer - < enable bit for channel x full transfer finish interrupt"]
pub type FtfieW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tfcs` reader - < transfer flow controller select"]
pub type TfcsR = crate::BitReader;
#[doc = "Field `tfcs` writer - < transfer flow controller select"]
pub type TfcsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `tm` reader - < transfer mode"]
pub type TmR = crate::FieldReader;
#[doc = "Field `tm` writer - < transfer mode"]
pub type TmW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `cmen` reader - < circulation mode"]
pub type CmenR = crate::BitReader;
#[doc = "Field `cmen` writer - < circulation mode"]
pub type CmenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pnaga` reader - < next address generation algorithm of peripheral"]
pub type PnagaR = crate::BitReader;
#[doc = "Field `pnaga` writer - < next address generation algorithm of peripheral"]
pub type PnagaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mnaga` reader - < next address generation algorithm of memory"]
pub type MnagaR = crate::BitReader;
#[doc = "Field `mnaga` writer - < next address generation algorithm of memory"]
pub type MnagaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pwidth` reader - < transfer width of peripheral"]
pub type PwidthR = crate::FieldReader;
#[doc = "Field `pwidth` writer - < transfer width of peripheral"]
pub type PwidthW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `mwidth` reader - < transfer width of memory"]
pub type MwidthR = crate::FieldReader;
#[doc = "Field `mwidth` writer - < transfer width of memory"]
pub type MwidthW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `paif` reader - < peripheral address increment fixed"]
pub type PaifR = crate::BitReader;
#[doc = "Field `paif` writer - < peripheral address increment fixed"]
pub type PaifW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `prio` reader - < priority level"]
pub type PrioR = crate::FieldReader;
#[doc = "Field `prio` writer - < priority level"]
pub type PrioW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `sbmen` reader - < switch-buffer mode enable"]
pub type SbmenR = crate::BitReader;
#[doc = "Field `sbmen` writer - < switch-buffer mode enable"]
pub type SbmenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mbs` reader - < memory buffer select"]
pub type MbsR = crate::BitReader;
#[doc = "Field `mbs` writer - < memory buffer select"]
pub type MbsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `pburst` reader - < transfer burst type of peripheral"]
pub type PburstR = crate::FieldReader;
#[doc = "Field `pburst` writer - < transfer burst type of peripheral"]
pub type PburstW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `mburst` reader - < transfer burst type of memory"]
pub type MburstR = crate::FieldReader;
#[doc = "Field `mburst` writer - < transfer burst type of memory"]
pub type MburstW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `perien` reader - < peripheral enable"]
pub type PerienR = crate::FieldReader;
#[doc = "Field `perien` writer - < peripheral enable"]
pub type PerienW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bit 0 - < channel x enable"]
    #[inline(always)]
    pub fn chen(&self) -> ChenR {
        ChenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < enable bit for channel x single data mode exception interrupt"]
    #[inline(always)]
    pub fn sdeie(&self) -> SdeieR {
        SdeieR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < enable bit for channel x transfer access error interrupt"]
    #[inline(always)]
    pub fn taeie(&self) -> TaeieR {
        TaeieR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < enable bit for channel x half transfer finish interrupt"]
    #[inline(always)]
    pub fn htfie(&self) -> HtfieR {
        HtfieR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < enable bit for channel x full transfer finish interrupt"]
    #[inline(always)]
    pub fn ftfie(&self) -> FtfieR {
        FtfieR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - < transfer flow controller select"]
    #[inline(always)]
    pub fn tfcs(&self) -> TfcsR {
        TfcsR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - < transfer mode"]
    #[inline(always)]
    pub fn tm(&self) -> TmR {
        TmR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - < circulation mode"]
    #[inline(always)]
    pub fn cmen(&self) -> CmenR {
        CmenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - < next address generation algorithm of peripheral"]
    #[inline(always)]
    pub fn pnaga(&self) -> PnagaR {
        PnagaR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - < next address generation algorithm of memory"]
    #[inline(always)]
    pub fn mnaga(&self) -> MnagaR {
        MnagaR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - < transfer width of peripheral"]
    #[inline(always)]
    pub fn pwidth(&self) -> PwidthR {
        PwidthR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - < transfer width of memory"]
    #[inline(always)]
    pub fn mwidth(&self) -> MwidthR {
        MwidthR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - < peripheral address increment fixed"]
    #[inline(always)]
    pub fn paif(&self) -> PaifR {
        PaifR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:17 - < priority level"]
    #[inline(always)]
    pub fn prio(&self) -> PrioR {
        PrioR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - < switch-buffer mode enable"]
    #[inline(always)]
    pub fn sbmen(&self) -> SbmenR {
        SbmenR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - < memory buffer select"]
    #[inline(always)]
    pub fn mbs(&self) -> MbsR {
        MbsR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 21:22 - < transfer burst type of peripheral"]
    #[inline(always)]
    pub fn pburst(&self) -> PburstR {
        PburstR::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bits 23:24 - < transfer burst type of memory"]
    #[inline(always)]
    pub fn mburst(&self) -> MburstR {
        MburstR::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:27 - < peripheral enable"]
    #[inline(always)]
    pub fn perien(&self) -> PerienR {
        PerienR::new(((self.bits >> 25) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - < channel x enable"]
    #[inline(always)]
    pub fn chen(&mut self) -> ChenW<'_, Ch7ctlSpec> {
        ChenW::new(self, 0)
    }
    #[doc = "Bit 1 - < enable bit for channel x single data mode exception interrupt"]
    #[inline(always)]
    pub fn sdeie(&mut self) -> SdeieW<'_, Ch7ctlSpec> {
        SdeieW::new(self, 1)
    }
    #[doc = "Bit 2 - < enable bit for channel x transfer access error interrupt"]
    #[inline(always)]
    pub fn taeie(&mut self) -> TaeieW<'_, Ch7ctlSpec> {
        TaeieW::new(self, 2)
    }
    #[doc = "Bit 3 - < enable bit for channel x half transfer finish interrupt"]
    #[inline(always)]
    pub fn htfie(&mut self) -> HtfieW<'_, Ch7ctlSpec> {
        HtfieW::new(self, 3)
    }
    #[doc = "Bit 4 - < enable bit for channel x full transfer finish interrupt"]
    #[inline(always)]
    pub fn ftfie(&mut self) -> FtfieW<'_, Ch7ctlSpec> {
        FtfieW::new(self, 4)
    }
    #[doc = "Bit 5 - < transfer flow controller select"]
    #[inline(always)]
    pub fn tfcs(&mut self) -> TfcsW<'_, Ch7ctlSpec> {
        TfcsW::new(self, 5)
    }
    #[doc = "Bits 6:7 - < transfer mode"]
    #[inline(always)]
    pub fn tm(&mut self) -> TmW<'_, Ch7ctlSpec> {
        TmW::new(self, 6)
    }
    #[doc = "Bit 8 - < circulation mode"]
    #[inline(always)]
    pub fn cmen(&mut self) -> CmenW<'_, Ch7ctlSpec> {
        CmenW::new(self, 8)
    }
    #[doc = "Bit 9 - < next address generation algorithm of peripheral"]
    #[inline(always)]
    pub fn pnaga(&mut self) -> PnagaW<'_, Ch7ctlSpec> {
        PnagaW::new(self, 9)
    }
    #[doc = "Bit 10 - < next address generation algorithm of memory"]
    #[inline(always)]
    pub fn mnaga(&mut self) -> MnagaW<'_, Ch7ctlSpec> {
        MnagaW::new(self, 10)
    }
    #[doc = "Bits 11:12 - < transfer width of peripheral"]
    #[inline(always)]
    pub fn pwidth(&mut self) -> PwidthW<'_, Ch7ctlSpec> {
        PwidthW::new(self, 11)
    }
    #[doc = "Bits 13:14 - < transfer width of memory"]
    #[inline(always)]
    pub fn mwidth(&mut self) -> MwidthW<'_, Ch7ctlSpec> {
        MwidthW::new(self, 13)
    }
    #[doc = "Bit 15 - < peripheral address increment fixed"]
    #[inline(always)]
    pub fn paif(&mut self) -> PaifW<'_, Ch7ctlSpec> {
        PaifW::new(self, 15)
    }
    #[doc = "Bits 16:17 - < priority level"]
    #[inline(always)]
    pub fn prio(&mut self) -> PrioW<'_, Ch7ctlSpec> {
        PrioW::new(self, 16)
    }
    #[doc = "Bit 18 - < switch-buffer mode enable"]
    #[inline(always)]
    pub fn sbmen(&mut self) -> SbmenW<'_, Ch7ctlSpec> {
        SbmenW::new(self, 18)
    }
    #[doc = "Bit 19 - < memory buffer select"]
    #[inline(always)]
    pub fn mbs(&mut self) -> MbsW<'_, Ch7ctlSpec> {
        MbsW::new(self, 19)
    }
    #[doc = "Bits 21:22 - < transfer burst type of peripheral"]
    #[inline(always)]
    pub fn pburst(&mut self) -> PburstW<'_, Ch7ctlSpec> {
        PburstW::new(self, 21)
    }
    #[doc = "Bits 23:24 - < transfer burst type of memory"]
    #[inline(always)]
    pub fn mburst(&mut self) -> MburstW<'_, Ch7ctlSpec> {
        MburstW::new(self, 23)
    }
    #[doc = "Bits 25:27 - < peripheral enable"]
    #[inline(always)]
    pub fn perien(&mut self) -> PerienW<'_, Ch7ctlSpec> {
        PerienW::new(self, 25)
    }
}
#[doc = "< DMA channel 7 control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ch7ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ch7ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch7ctlSpec;
impl crate::RegisterSpec for Ch7ctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch7ctl::R`](R) reader structure"]
impl crate::Readable for Ch7ctlSpec {}
#[doc = "`write(|w| ..)` method takes [`ch7ctl::W`](W) writer structure"]
impl crate::Writable for Ch7ctlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets ch7ctl to value 0"]
impl crate::Resettable for Ch7ctlSpec {}
