#[doc = "Register `DBG_MAP` reader"]
pub type R = crate::R<DbgMapSpec>;
#[doc = "Register `DBG_MAP` writer"]
pub type W = crate::W<DbgMapSpec>;
#[doc = "Field `GPIO_PIN5_MUX_SEL` reader - use for debug"]
pub type GpioPin5MuxSelR = crate::BitReader;
#[doc = "Field `GPIO_PIN5_MUX_SEL` writer - use for debug"]
pub type GpioPin5MuxSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN4_MUX_SEL` reader - use for debug"]
pub type GpioPin4MuxSelR = crate::BitReader;
#[doc = "Field `GPIO_PIN4_MUX_SEL` writer - use for debug"]
pub type GpioPin4MuxSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN3_MUX_SEL` reader - use for debug"]
pub type GpioPin3MuxSelR = crate::BitReader;
#[doc = "Field `GPIO_PIN3_MUX_SEL` writer - use for debug"]
pub type GpioPin3MuxSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN2_MUX_SEL` reader - use for debug"]
pub type GpioPin2MuxSelR = crate::BitReader;
#[doc = "Field `GPIO_PIN2_MUX_SEL` writer - use for debug"]
pub type GpioPin2MuxSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN1_MUX_SEL` reader - use for debug"]
pub type GpioPin1MuxSelR = crate::BitReader;
#[doc = "Field `GPIO_PIN1_MUX_SEL` writer - use for debug"]
pub type GpioPin1MuxSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN0_MUX_SEL` reader - use for debug"]
pub type GpioPin0MuxSelR = crate::BitReader;
#[doc = "Field `GPIO_PIN0_MUX_SEL` writer - use for debug"]
pub type GpioPin0MuxSelW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `GPIO_PIN5_FUN_SEL` reader - use for debug"]
pub type GpioPin5FunSelR = crate::FieldReader;
#[doc = "Field `GPIO_PIN5_FUN_SEL` writer - use for debug"]
pub type GpioPin5FunSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `GPIO_PIN4_FUN_SEL` reader - use for debug"]
pub type GpioPin4FunSelR = crate::FieldReader;
#[doc = "Field `GPIO_PIN4_FUN_SEL` writer - use for debug"]
pub type GpioPin4FunSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `GPIO_PIN3_FUN_SEL` reader - use for debug"]
pub type GpioPin3FunSelR = crate::FieldReader;
#[doc = "Field `GPIO_PIN3_FUN_SEL` writer - use for debug"]
pub type GpioPin3FunSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `GPIO_PIN2_FUN_SEL` reader - use for debug"]
pub type GpioPin2FunSelR = crate::FieldReader;
#[doc = "Field `GPIO_PIN2_FUN_SEL` writer - use for debug"]
pub type GpioPin2FunSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `GPIO_PIN1_FUN_SEL` reader - use for debug"]
pub type GpioPin1FunSelR = crate::FieldReader;
#[doc = "Field `GPIO_PIN1_FUN_SEL` writer - use for debug"]
pub type GpioPin1FunSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `GPIO_PIN0_FUN_SEL` reader - use for debug"]
pub type GpioPin0FunSelR = crate::FieldReader;
#[doc = "Field `GPIO_PIN0_FUN_SEL` writer - use for debug"]
pub type GpioPin0FunSelW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bit 2 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin5_mux_sel(&self) -> GpioPin5MuxSelR {
        GpioPin5MuxSelR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin4_mux_sel(&self) -> GpioPin4MuxSelR {
        GpioPin4MuxSelR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin3_mux_sel(&self) -> GpioPin3MuxSelR {
        GpioPin3MuxSelR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin2_mux_sel(&self) -> GpioPin2MuxSelR {
        GpioPin2MuxSelR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin1_mux_sel(&self) -> GpioPin1MuxSelR {
        GpioPin1MuxSelR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin0_mux_sel(&self) -> GpioPin0MuxSelR {
        GpioPin0MuxSelR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:11 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin5_fun_sel(&self) -> GpioPin5FunSelR {
        GpioPin5FunSelR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin4_fun_sel(&self) -> GpioPin4FunSelR {
        GpioPin4FunSelR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin3_fun_sel(&self) -> GpioPin3FunSelR {
        GpioPin3FunSelR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin2_fun_sel(&self) -> GpioPin2FunSelR {
        GpioPin2FunSelR::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin1_fun_sel(&self) -> GpioPin1FunSelR {
        GpioPin1FunSelR::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin0_fun_sel(&self) -> GpioPin0FunSelR {
        GpioPin0FunSelR::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bit 2 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin5_mux_sel(&mut self) -> GpioPin5MuxSelW<'_, DbgMapSpec> {
        GpioPin5MuxSelW::new(self, 2)
    }
    #[doc = "Bit 3 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin4_mux_sel(&mut self) -> GpioPin4MuxSelW<'_, DbgMapSpec> {
        GpioPin4MuxSelW::new(self, 3)
    }
    #[doc = "Bit 4 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin3_mux_sel(&mut self) -> GpioPin3MuxSelW<'_, DbgMapSpec> {
        GpioPin3MuxSelW::new(self, 4)
    }
    #[doc = "Bit 5 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin2_mux_sel(&mut self) -> GpioPin2MuxSelW<'_, DbgMapSpec> {
        GpioPin2MuxSelW::new(self, 5)
    }
    #[doc = "Bit 6 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin1_mux_sel(&mut self) -> GpioPin1MuxSelW<'_, DbgMapSpec> {
        GpioPin1MuxSelW::new(self, 6)
    }
    #[doc = "Bit 7 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin0_mux_sel(&mut self) -> GpioPin0MuxSelW<'_, DbgMapSpec> {
        GpioPin0MuxSelW::new(self, 7)
    }
    #[doc = "Bits 8:11 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin5_fun_sel(&mut self) -> GpioPin5FunSelW<'_, DbgMapSpec> {
        GpioPin5FunSelW::new(self, 8)
    }
    #[doc = "Bits 12:15 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin4_fun_sel(&mut self) -> GpioPin4FunSelW<'_, DbgMapSpec> {
        GpioPin4FunSelW::new(self, 12)
    }
    #[doc = "Bits 16:19 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin3_fun_sel(&mut self) -> GpioPin3FunSelW<'_, DbgMapSpec> {
        GpioPin3FunSelW::new(self, 16)
    }
    #[doc = "Bits 20:23 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin2_fun_sel(&mut self) -> GpioPin2FunSelW<'_, DbgMapSpec> {
        GpioPin2FunSelW::new(self, 20)
    }
    #[doc = "Bits 24:27 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin1_fun_sel(&mut self) -> GpioPin1FunSelW<'_, DbgMapSpec> {
        GpioPin1FunSelW::new(self, 24)
    }
    #[doc = "Bits 28:31 - use for debug"]
    #[inline(always)]
    pub fn gpio_pin0_fun_sel(&mut self) -> GpioPin0FunSelW<'_, DbgMapSpec> {
        GpioPin0FunSelW::new(self, 28)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbgMapSpec;
impl crate::RegisterSpec for DbgMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbg_map::R`](R) reader structure"]
impl crate::Readable for DbgMapSpec {}
#[doc = "`write(|w| ..)` method takes [`dbg_map::W`](W) writer structure"]
impl crate::Writable for DbgMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBG_MAP to value 0"]
impl crate::Resettable for DbgMapSpec {}
