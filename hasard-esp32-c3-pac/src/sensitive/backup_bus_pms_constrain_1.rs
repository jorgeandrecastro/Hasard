#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_1` reader"]
pub type R = crate::R<BackupBusPmsConstrain1Spec>;
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_1` writer"]
pub type W = crate::W<BackupBusPmsConstrain1Spec>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_UART` reader - backup_bus_pms_constrain_uart"]
pub type BackupBusPmsConstrainUartR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_UART` writer - backup_bus_pms_constrain_uart"]
pub type BackupBusPmsConstrainUartW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_G0SPI_1` reader - backup_bus_pms_constrain_g0spi_1"]
pub type BackupBusPmsConstrainG0spi1R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_G0SPI_1` writer - backup_bus_pms_constrain_g0spi_1"]
pub type BackupBusPmsConstrainG0spi1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_G0SPI_0` reader - backup_bus_pms_constrain_g0spi_0"]
pub type BackupBusPmsConstrainG0spi0R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_G0SPI_0` writer - backup_bus_pms_constrain_g0spi_0"]
pub type BackupBusPmsConstrainG0spi0W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_GPIO` reader - backup_bus_pms_constrain_gpio"]
pub type BackupBusPmsConstrainGpioR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_GPIO` writer - backup_bus_pms_constrain_gpio"]
pub type BackupBusPmsConstrainGpioW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_FE2` reader - backup_bus_pms_constrain_fe2"]
pub type BackupBusPmsConstrainFe2R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_FE2` writer - backup_bus_pms_constrain_fe2"]
pub type BackupBusPmsConstrainFe2W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_FE` reader - backup_bus_pms_constrain_fe"]
pub type BackupBusPmsConstrainFeR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_FE` writer - backup_bus_pms_constrain_fe"]
pub type BackupBusPmsConstrainFeW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_TIMER` reader - backup_bus_pms_constrain_timer"]
pub type BackupBusPmsConstrainTimerR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_TIMER` writer - backup_bus_pms_constrain_timer"]
pub type BackupBusPmsConstrainTimerW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_RTC` reader - backup_bus_pms_constrain_rtc"]
pub type BackupBusPmsConstrainRtcR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_RTC` writer - backup_bus_pms_constrain_rtc"]
pub type BackupBusPmsConstrainRtcW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_IO_MUX` reader - backup_bus_pms_constrain_io_mux"]
pub type BackupBusPmsConstrainIoMuxR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_IO_MUX` writer - backup_bus_pms_constrain_io_mux"]
pub type BackupBusPmsConstrainIoMuxW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_WDG` reader - backup_bus_pms_constrain_wdg"]
pub type BackupBusPmsConstrainWdgR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_WDG` writer - backup_bus_pms_constrain_wdg"]
pub type BackupBusPmsConstrainWdgW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_MISC` reader - backup_bus_pms_constrain_misc"]
pub type BackupBusPmsConstrainMiscR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_MISC` writer - backup_bus_pms_constrain_misc"]
pub type BackupBusPmsConstrainMiscW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_I2C` reader - backup_bus_pms_constrain_i2c"]
pub type BackupBusPmsConstrainI2cR = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_I2C` writer - backup_bus_pms_constrain_i2c"]
pub type BackupBusPmsConstrainI2cW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_UART1` reader - backup_bus_pms_constrain_uart1"]
pub type BackupBusPmsConstrainUart1R = crate::FieldReader;
#[doc = "Field `BACKUP_BUS_PMS_CONSTRAIN_UART1` writer - backup_bus_pms_constrain_uart1"]
pub type BackupBusPmsConstrainUart1W<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - backup_bus_pms_constrain_uart"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart(&self) -> BackupBusPmsConstrainUartR {
        BackupBusPmsConstrainUartR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - backup_bus_pms_constrain_g0spi_1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_1(&self) -> BackupBusPmsConstrainG0spi1R {
        BackupBusPmsConstrainG0spi1R::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_g0spi_0"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_0(&self) -> BackupBusPmsConstrainG0spi0R {
        BackupBusPmsConstrainG0spi0R::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_gpio"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_gpio(&self) -> BackupBusPmsConstrainGpioR {
        BackupBusPmsConstrainGpioR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - backup_bus_pms_constrain_fe2"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe2(&self) -> BackupBusPmsConstrainFe2R {
        BackupBusPmsConstrainFe2R::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - backup_bus_pms_constrain_fe"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe(&self) -> BackupBusPmsConstrainFeR {
        BackupBusPmsConstrainFeR::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - backup_bus_pms_constrain_timer"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timer(&self) -> BackupBusPmsConstrainTimerR {
        BackupBusPmsConstrainTimerR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_rtc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtc(&self) -> BackupBusPmsConstrainRtcR {
        BackupBusPmsConstrainRtcR::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - backup_bus_pms_constrain_io_mux"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_io_mux(&self) -> BackupBusPmsConstrainIoMuxR {
        BackupBusPmsConstrainIoMuxR::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - backup_bus_pms_constrain_wdg"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_wdg(&self) -> BackupBusPmsConstrainWdgR {
        BackupBusPmsConstrainWdgR::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 24:25 - backup_bus_pms_constrain_misc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_misc(&self) -> BackupBusPmsConstrainMiscR {
        BackupBusPmsConstrainMiscR::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - backup_bus_pms_constrain_i2c"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c(&self) -> BackupBusPmsConstrainI2cR {
        BackupBusPmsConstrainI2cR::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 30:31 - backup_bus_pms_constrain_uart1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart1(&self) -> BackupBusPmsConstrainUart1R {
        BackupBusPmsConstrainUart1R::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - backup_bus_pms_constrain_uart"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart(&mut self) -> BackupBusPmsConstrainUartW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainUartW::new(self, 0)
    }
    #[doc = "Bits 2:3 - backup_bus_pms_constrain_g0spi_1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_1(&mut self) -> BackupBusPmsConstrainG0spi1W<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainG0spi1W::new(self, 2)
    }
    #[doc = "Bits 4:5 - backup_bus_pms_constrain_g0spi_0"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_g0spi_0(&mut self) -> BackupBusPmsConstrainG0spi0W<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainG0spi0W::new(self, 4)
    }
    #[doc = "Bits 6:7 - backup_bus_pms_constrain_gpio"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_gpio(&mut self) -> BackupBusPmsConstrainGpioW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainGpioW::new(self, 6)
    }
    #[doc = "Bits 8:9 - backup_bus_pms_constrain_fe2"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe2(&mut self) -> BackupBusPmsConstrainFe2W<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainFe2W::new(self, 8)
    }
    #[doc = "Bits 10:11 - backup_bus_pms_constrain_fe"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_fe(&mut self) -> BackupBusPmsConstrainFeW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainFeW::new(self, 10)
    }
    #[doc = "Bits 12:13 - backup_bus_pms_constrain_timer"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timer(&mut self) -> BackupBusPmsConstrainTimerW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainTimerW::new(self, 12)
    }
    #[doc = "Bits 14:15 - backup_bus_pms_constrain_rtc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtc(&mut self) -> BackupBusPmsConstrainRtcW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainRtcW::new(self, 14)
    }
    #[doc = "Bits 16:17 - backup_bus_pms_constrain_io_mux"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_io_mux(&mut self) -> BackupBusPmsConstrainIoMuxW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainIoMuxW::new(self, 16)
    }
    #[doc = "Bits 18:19 - backup_bus_pms_constrain_wdg"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_wdg(&mut self) -> BackupBusPmsConstrainWdgW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainWdgW::new(self, 18)
    }
    #[doc = "Bits 24:25 - backup_bus_pms_constrain_misc"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_misc(&mut self) -> BackupBusPmsConstrainMiscW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainMiscW::new(self, 24)
    }
    #[doc = "Bits 26:27 - backup_bus_pms_constrain_i2c"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c(&mut self) -> BackupBusPmsConstrainI2cW<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainI2cW::new(self, 26)
    }
    #[doc = "Bits 30:31 - backup_bus_pms_constrain_uart1"]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uart1(&mut self) -> BackupBusPmsConstrainUart1W<'_, BackupBusPmsConstrain1Spec> {
        BackupBusPmsConstrainUart1W::new(self, 30)
    }
}
#[doc = "SENSITIVE_BACKUP_BUS_PMS_CONSTRAIN_1_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`backup_bus_pms_constrain_1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`backup_bus_pms_constrain_1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BackupBusPmsConstrain1Spec;
impl crate::RegisterSpec for BackupBusPmsConstrain1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`backup_bus_pms_constrain_1::R`](R) reader structure"]
impl crate::Readable for BackupBusPmsConstrain1Spec {}
#[doc = "`write(|w| ..)` method takes [`backup_bus_pms_constrain_1::W`](W) writer structure"]
impl crate::Writable for BackupBusPmsConstrain1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BACKUP_BUS_PMS_CONSTRAIN_1 to value 0xcf0f_ffff"]
impl crate::Resettable for BackupBusPmsConstrain1Spec {
    const RESET_VALUE: u32 = 0xcf0f_ffff;
}
