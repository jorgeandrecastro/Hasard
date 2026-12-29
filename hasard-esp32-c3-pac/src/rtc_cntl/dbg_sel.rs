#[doc = "Register `DBG_SEL` reader"]
pub type R = crate::R<DbgSelSpec>;
#[doc = "Register `DBG_SEL` writer"]
pub type W = crate::W<DbgSelSpec>;
#[doc = "Field `DEBUG_12M_NO_GATING` reader - use for debug"]
pub type Debug12mNoGatingR = crate::BitReader;
#[doc = "Field `DEBUG_12M_NO_GATING` writer - use for debug"]
pub type Debug12mNoGatingW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `DEBUG_BIT_SEL` reader - use for debug"]
pub type DebugBitSelR = crate::FieldReader;
#[doc = "Field `DEBUG_BIT_SEL` writer - use for debug"]
pub type DebugBitSelW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DEBUG_SEL0` reader - use for debug"]
pub type DebugSel0R = crate::FieldReader;
#[doc = "Field `DEBUG_SEL0` writer - use for debug"]
pub type DebugSel0W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DEBUG_SEL1` reader - use for debug"]
pub type DebugSel1R = crate::FieldReader;
#[doc = "Field `DEBUG_SEL1` writer - use for debug"]
pub type DebugSel1W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DEBUG_SEL2` reader - use for debug"]
pub type DebugSel2R = crate::FieldReader;
#[doc = "Field `DEBUG_SEL2` writer - use for debug"]
pub type DebugSel2W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DEBUG_SEL3` reader - use for debug"]
pub type DebugSel3R = crate::FieldReader;
#[doc = "Field `DEBUG_SEL3` writer - use for debug"]
pub type DebugSel3W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `DEBUG_SEL4` reader - use for debug"]
pub type DebugSel4R = crate::FieldReader;
#[doc = "Field `DEBUG_SEL4` writer - use for debug"]
pub type DebugSel4W<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bit 1 - use for debug"]
    #[inline(always)]
    pub fn debug_12m_no_gating(&self) -> Debug12mNoGatingR {
        Debug12mNoGatingR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:6 - use for debug"]
    #[inline(always)]
    pub fn debug_bit_sel(&self) -> DebugBitSelR {
        DebugBitSelR::new(((self.bits >> 2) & 0x1f) as u8)
    }
    #[doc = "Bits 7:11 - use for debug"]
    #[inline(always)]
    pub fn debug_sel0(&self) -> DebugSel0R {
        DebugSel0R::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bits 12:16 - use for debug"]
    #[inline(always)]
    pub fn debug_sel1(&self) -> DebugSel1R {
        DebugSel1R::new(((self.bits >> 12) & 0x1f) as u8)
    }
    #[doc = "Bits 17:21 - use for debug"]
    #[inline(always)]
    pub fn debug_sel2(&self) -> DebugSel2R {
        DebugSel2R::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:26 - use for debug"]
    #[inline(always)]
    pub fn debug_sel3(&self) -> DebugSel3R {
        DebugSel3R::new(((self.bits >> 22) & 0x1f) as u8)
    }
    #[doc = "Bits 27:31 - use for debug"]
    #[inline(always)]
    pub fn debug_sel4(&self) -> DebugSel4R {
        DebugSel4R::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 1 - use for debug"]
    #[inline(always)]
    pub fn debug_12m_no_gating(&mut self) -> Debug12mNoGatingW<'_, DbgSelSpec> {
        Debug12mNoGatingW::new(self, 1)
    }
    #[doc = "Bits 2:6 - use for debug"]
    #[inline(always)]
    pub fn debug_bit_sel(&mut self) -> DebugBitSelW<'_, DbgSelSpec> {
        DebugBitSelW::new(self, 2)
    }
    #[doc = "Bits 7:11 - use for debug"]
    #[inline(always)]
    pub fn debug_sel0(&mut self) -> DebugSel0W<'_, DbgSelSpec> {
        DebugSel0W::new(self, 7)
    }
    #[doc = "Bits 12:16 - use for debug"]
    #[inline(always)]
    pub fn debug_sel1(&mut self) -> DebugSel1W<'_, DbgSelSpec> {
        DebugSel1W::new(self, 12)
    }
    #[doc = "Bits 17:21 - use for debug"]
    #[inline(always)]
    pub fn debug_sel2(&mut self) -> DebugSel2W<'_, DbgSelSpec> {
        DebugSel2W::new(self, 17)
    }
    #[doc = "Bits 22:26 - use for debug"]
    #[inline(always)]
    pub fn debug_sel3(&mut self) -> DebugSel3W<'_, DbgSelSpec> {
        DebugSel3W::new(self, 22)
    }
    #[doc = "Bits 27:31 - use for debug"]
    #[inline(always)]
    pub fn debug_sel4(&mut self) -> DebugSel4W<'_, DbgSelSpec> {
        DebugSel4W::new(self, 27)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`dbg_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dbg_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DbgSelSpec;
impl crate::RegisterSpec for DbgSelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dbg_sel::R`](R) reader structure"]
impl crate::Readable for DbgSelSpec {}
#[doc = "`write(|w| ..)` method takes [`dbg_sel::W`](W) writer structure"]
impl crate::Writable for DbgSelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DBG_SEL to value 0"]
impl crate::Resettable for DbgSelSpec {}
