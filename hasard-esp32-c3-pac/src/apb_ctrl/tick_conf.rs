#[doc = "Register `TICK_CONF` reader"]
pub type R = crate::R<TickConfSpec>;
#[doc = "Register `TICK_CONF` writer"]
pub type W = crate::W<TickConfSpec>;
#[doc = "Field `XTAL_TICK_NUM` reader - reg_xtal_tick_num"]
pub type XtalTickNumR = crate::FieldReader;
#[doc = "Field `XTAL_TICK_NUM` writer - reg_xtal_tick_num"]
pub type XtalTickNumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `CK8M_TICK_NUM` reader - reg_ck8m_tick_num"]
pub type Ck8mTickNumR = crate::FieldReader;
#[doc = "Field `CK8M_TICK_NUM` writer - reg_ck8m_tick_num"]
pub type Ck8mTickNumW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `TICK_ENABLE` reader - reg_tick_enable"]
pub type TickEnableR = crate::BitReader;
#[doc = "Field `TICK_ENABLE` writer - reg_tick_enable"]
pub type TickEnableW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:7 - reg_xtal_tick_num"]
    #[inline(always)]
    pub fn xtal_tick_num(&self) -> XtalTickNumR {
        XtalTickNumR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - reg_ck8m_tick_num"]
    #[inline(always)]
    pub fn ck8m_tick_num(&self) -> Ck8mTickNumR {
        Ck8mTickNumR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - reg_tick_enable"]
    #[inline(always)]
    pub fn tick_enable(&self) -> TickEnableR {
        TickEnableR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - reg_xtal_tick_num"]
    #[inline(always)]
    pub fn xtal_tick_num(&mut self) -> XtalTickNumW<'_, TickConfSpec> {
        XtalTickNumW::new(self, 0)
    }
    #[doc = "Bits 8:15 - reg_ck8m_tick_num"]
    #[inline(always)]
    pub fn ck8m_tick_num(&mut self) -> Ck8mTickNumW<'_, TickConfSpec> {
        Ck8mTickNumW::new(self, 8)
    }
    #[doc = "Bit 16 - reg_tick_enable"]
    #[inline(always)]
    pub fn tick_enable(&mut self) -> TickEnableW<'_, TickConfSpec> {
        TickEnableW::new(self, 16)
    }
}
#[doc = "APB_CTRL_TICK_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`tick_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tick_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TickConfSpec;
impl crate::RegisterSpec for TickConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tick_conf::R`](R) reader structure"]
impl crate::Readable for TickConfSpec {}
#[doc = "`write(|w| ..)` method takes [`tick_conf::W`](W) writer structure"]
impl crate::Writable for TickConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TICK_CONF to value 0x0001_0727"]
impl crate::Resettable for TickConfSpec {
    const RESET_VALUE: u32 = 0x0001_0727;
}
