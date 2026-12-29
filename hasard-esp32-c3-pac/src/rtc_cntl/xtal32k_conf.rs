#[doc = "Register `XTAL32K_CONF` reader"]
pub type R = crate::R<Xtal32kConfSpec>;
#[doc = "Register `XTAL32K_CONF` writer"]
pub type W = crate::W<Xtal32kConfSpec>;
#[doc = "Field `XTAL32K_RETURN_WAIT` reader - cycles to wait to return noral xtal 32k"]
pub type Xtal32kReturnWaitR = crate::FieldReader;
#[doc = "Field `XTAL32K_RETURN_WAIT` writer - cycles to wait to return noral xtal 32k"]
pub type Xtal32kReturnWaitW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `XTAL32K_RESTART_WAIT` reader - cycles to wait to repower on xtal 32k"]
pub type Xtal32kRestartWaitR = crate::FieldReader<u16>;
#[doc = "Field `XTAL32K_RESTART_WAIT` writer - cycles to wait to repower on xtal 32k"]
pub type Xtal32kRestartWaitW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `XTAL32K_WDT_TIMEOUT` reader - If no clock detected for this amount of time"]
pub type Xtal32kWdtTimeoutR = crate::FieldReader;
#[doc = "Field `XTAL32K_WDT_TIMEOUT` writer - If no clock detected for this amount of time"]
pub type Xtal32kWdtTimeoutW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `XTAL32K_STABLE_THRES` reader - if restarted xtal32k period is smaller than this"]
pub type Xtal32kStableThresR = crate::FieldReader;
#[doc = "Field `XTAL32K_STABLE_THRES` writer - if restarted xtal32k period is smaller than this"]
pub type Xtal32kStableThresW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - cycles to wait to return noral xtal 32k"]
    #[inline(always)]
    pub fn xtal32k_return_wait(&self) -> Xtal32kReturnWaitR {
        Xtal32kReturnWaitR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:19 - cycles to wait to repower on xtal 32k"]
    #[inline(always)]
    pub fn xtal32k_restart_wait(&self) -> Xtal32kRestartWaitR {
        Xtal32kRestartWaitR::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bits 20:27 - If no clock detected for this amount of time"]
    #[inline(always)]
    pub fn xtal32k_wdt_timeout(&self) -> Xtal32kWdtTimeoutR {
        Xtal32kWdtTimeoutR::new(((self.bits >> 20) & 0xff) as u8)
    }
    #[doc = "Bits 28:31 - if restarted xtal32k period is smaller than this"]
    #[inline(always)]
    pub fn xtal32k_stable_thres(&self) -> Xtal32kStableThresR {
        Xtal32kStableThresR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - cycles to wait to return noral xtal 32k"]
    #[inline(always)]
    pub fn xtal32k_return_wait(&mut self) -> Xtal32kReturnWaitW<'_, Xtal32kConfSpec> {
        Xtal32kReturnWaitW::new(self, 0)
    }
    #[doc = "Bits 4:19 - cycles to wait to repower on xtal 32k"]
    #[inline(always)]
    pub fn xtal32k_restart_wait(&mut self) -> Xtal32kRestartWaitW<'_, Xtal32kConfSpec> {
        Xtal32kRestartWaitW::new(self, 4)
    }
    #[doc = "Bits 20:27 - If no clock detected for this amount of time"]
    #[inline(always)]
    pub fn xtal32k_wdt_timeout(&mut self) -> Xtal32kWdtTimeoutW<'_, Xtal32kConfSpec> {
        Xtal32kWdtTimeoutW::new(self, 20)
    }
    #[doc = "Bits 28:31 - if restarted xtal32k period is smaller than this"]
    #[inline(always)]
    pub fn xtal32k_stable_thres(&mut self) -> Xtal32kStableThresW<'_, Xtal32kConfSpec> {
        Xtal32kStableThresW::new(self, 28)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`xtal32k_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`xtal32k_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Xtal32kConfSpec;
impl crate::RegisterSpec for Xtal32kConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`xtal32k_conf::R`](R) reader structure"]
impl crate::Readable for Xtal32kConfSpec {}
#[doc = "`write(|w| ..)` method takes [`xtal32k_conf::W`](W) writer structure"]
impl crate::Writable for Xtal32kConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets XTAL32K_CONF to value 0x0ff0_0000"]
impl crate::Resettable for Xtal32kConfSpec {
    const RESET_VALUE: u32 = 0x0ff0_0000;
}
