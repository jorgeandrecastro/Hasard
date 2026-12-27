#[doc = "Register `operate_sw` reader"]
pub type R = crate::R<OperateSwSpec>;
#[doc = "Register `operate_sw` writer"]
pub type W = crate::W<OperateSwSpec>;
#[doc = "Field `addr_sw_reg` reader - "]
pub type AddrSwRegR = crate::FieldReader<u32>;
#[doc = "Field `addr_sw_reg` writer - "]
pub type AddrSwRegW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `op_type_sw` reader - "]
pub type OpTypeSwR = crate::FieldReader;
#[doc = "Field `op_type_sw` writer - "]
pub type OpTypeSwW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `op_sw` reader - "]
pub type OpSwR = crate::BitReader;
#[doc = "Field `op_sw` writer - "]
pub type OpSwW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `wp_value` reader - "]
pub type WpValueR = crate::BitReader;
#[doc = "Field `wp_value` writer - "]
pub type WpValueW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `busy_sw` reader - "]
pub type BusySwR = crate::BitReader;
#[doc = "Field `busy_sw` writer - "]
pub type BusySwW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn addr_sw_reg(&self) -> AddrSwRegR {
        AddrSwRegR::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:28"]
    #[inline(always)]
    pub fn op_type_sw(&self) -> OpTypeSwR {
        OpTypeSwR::new(((self.bits >> 24) & 0x1f) as u8)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn op_sw(&self) -> OpSwR {
        OpSwR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn wp_value(&self) -> WpValueR {
        WpValueR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn busy_sw(&self) -> BusySwR {
        BusySwR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn addr_sw_reg(&mut self) -> AddrSwRegW<'_, OperateSwSpec> {
        AddrSwRegW::new(self, 0)
    }
    #[doc = "Bits 24:28"]
    #[inline(always)]
    pub fn op_type_sw(&mut self) -> OpTypeSwW<'_, OperateSwSpec> {
        OpTypeSwW::new(self, 24)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn op_sw(&mut self) -> OpSwW<'_, OperateSwSpec> {
        OpSwW::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn wp_value(&mut self) -> WpValueW<'_, OperateSwSpec> {
        WpValueW::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn busy_sw(&mut self) -> BusySwW<'_, OperateSwSpec> {
        BusySwW::new(self, 31)
    }
}
#[doc = "operate_sw register\n\nYou can [`read`](crate::Reg::read) this register and get [`operate_sw::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`operate_sw::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct OperateSwSpec;
impl crate::RegisterSpec for OperateSwSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`operate_sw::R`](R) reader structure"]
impl crate::Readable for OperateSwSpec {}
#[doc = "`write(|w| ..)` method takes [`operate_sw::W`](W) writer structure"]
impl crate::Writable for OperateSwSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets operate_sw to value 0"]
impl crate::Resettable for OperateSwSpec {}
