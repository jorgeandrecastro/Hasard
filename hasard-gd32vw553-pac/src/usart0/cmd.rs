#[doc = "Register `cmd` reader"]
pub type R = crate::R<CmdSpec>;
#[doc = "Register `cmd` writer"]
pub type W = crate::W<CmdSpec>;
#[doc = "Field `sbkcmd` reader - < send break command"]
pub type SbkcmdR = crate::BitReader;
#[doc = "Field `sbkcmd` writer - < send break command"]
pub type SbkcmdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `mmcmd` reader - < mute mode command"]
pub type MmcmdR = crate::BitReader;
#[doc = "Field `mmcmd` writer - < mute mode command"]
pub type MmcmdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `rxfcmd` reader - < receive data flush command"]
pub type RxfcmdR = crate::BitReader;
#[doc = "Field `rxfcmd` writer - < receive data flush command"]
pub type RxfcmdW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `txfcmd` reader - < transmit data flush request"]
pub type TxfcmdR = crate::BitReader;
#[doc = "Field `txfcmd` writer - < transmit data flush request"]
pub type TxfcmdW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - < send break command"]
    #[inline(always)]
    pub fn sbkcmd(&self) -> SbkcmdR {
        SbkcmdR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - < mute mode command"]
    #[inline(always)]
    pub fn mmcmd(&self) -> MmcmdR {
        MmcmdR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - < receive data flush command"]
    #[inline(always)]
    pub fn rxfcmd(&self) -> RxfcmdR {
        RxfcmdR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - < transmit data flush request"]
    #[inline(always)]
    pub fn txfcmd(&self) -> TxfcmdR {
        TxfcmdR::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 1 - < send break command"]
    #[inline(always)]
    pub fn sbkcmd(&mut self) -> SbkcmdW<'_, CmdSpec> {
        SbkcmdW::new(self, 1)
    }
    #[doc = "Bit 2 - < mute mode command"]
    #[inline(always)]
    pub fn mmcmd(&mut self) -> MmcmdW<'_, CmdSpec> {
        MmcmdW::new(self, 2)
    }
    #[doc = "Bit 3 - < receive data flush command"]
    #[inline(always)]
    pub fn rxfcmd(&mut self) -> RxfcmdW<'_, CmdSpec> {
        RxfcmdW::new(self, 3)
    }
    #[doc = "Bit 4 - < transmit data flush request"]
    #[inline(always)]
    pub fn txfcmd(&mut self) -> TxfcmdW<'_, CmdSpec> {
        TxfcmdW::new(self, 4)
    }
}
#[doc = "< USART command register\n\nYou can [`read`](crate::Reg::read) this register and get [`cmd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cmd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CmdSpec;
impl crate::RegisterSpec for CmdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cmd::R`](R) reader structure"]
impl crate::Readable for CmdSpec {}
#[doc = "`write(|w| ..)` method takes [`cmd::W`](W) writer structure"]
impl crate::Writable for CmdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets cmd to value 0"]
impl crate::Resettable for CmdSpec {}
