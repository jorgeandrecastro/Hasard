#[doc = "Register `debug13` reader"]
pub type R = crate::R<Debug13Spec>;
#[doc = "Register `debug13` writer"]
pub type W = crate::W<Debug13Spec>;
#[doc = "Field `dbgmdmbank0mux` reader - "]
pub type Dbgmdmbank0muxR = crate::FieldReader;
#[doc = "Field `dbgmdmbank0mux` writer - "]
pub type Dbgmdmbank0muxW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `dbgmdmbank1mux` reader - "]
pub type Dbgmdmbank1muxR = crate::FieldReader;
#[doc = "Field `dbgmdmbank1mux` writer - "]
pub type Dbgmdmbank1muxW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `smpsource` reader - "]
pub type SmpsourceR = crate::FieldReader;
#[doc = "Field `smpsource` writer - "]
pub type SmpsourceW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `dbgmacclksel` reader - "]
pub type DbgmacclkselR = crate::BitReader;
#[doc = "Field `dbgmacclksel` writer - "]
pub type DbgmacclkselW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn dbgmdmbank0mux(&self) -> Dbgmdmbank0muxR {
        Dbgmdmbank0muxR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn dbgmdmbank1mux(&self) -> Dbgmdmbank1muxR {
        Dbgmdmbank1muxR::new(((self.bits >> 8) & 0x1f) as u8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn smpsource(&self) -> SmpsourceR {
        SmpsourceR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn dbgmacclksel(&self) -> DbgmacclkselR {
        DbgmacclkselR::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn dbgmdmbank0mux(&mut self) -> Dbgmdmbank0muxW<'_, Debug13Spec> {
        Dbgmdmbank0muxW::new(self, 0)
    }
    #[doc = "Bits 8:12"]
    #[inline(always)]
    pub fn dbgmdmbank1mux(&mut self) -> Dbgmdmbank1muxW<'_, Debug13Spec> {
        Dbgmdmbank1muxW::new(self, 8)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn smpsource(&mut self) -> SmpsourceW<'_, Debug13Spec> {
        SmpsourceW::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn dbgmacclksel(&mut self) -> DbgmacclkselW<'_, Debug13Spec> {
        DbgmacclkselW::new(self, 20)
    }
}
#[doc = "debug13 register\n\nYou can [`read`](crate::Reg::read) this register and get [`debug13::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`debug13::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Debug13Spec;
impl crate::RegisterSpec for Debug13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`debug13::R`](R) reader structure"]
impl crate::Readable for Debug13Spec {}
#[doc = "`write(|w| ..)` method takes [`debug13::W`](W) writer structure"]
impl crate::Writable for Debug13Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets debug13 to value 0"]
impl crate::Resettable for Debug13Spec {}
