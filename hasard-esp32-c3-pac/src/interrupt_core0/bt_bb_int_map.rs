#[doc = "Register `BT_BB_INT_MAP` reader"]
pub type R = crate::R<BtBbIntMapSpec>;
#[doc = "Register `BT_BB_INT_MAP` writer"]
pub type W = crate::W<BtBbIntMapSpec>;
#[doc = "Field `BT_BB_INT_MAP` reader - reg_core0_bt_bb_int_map"]
pub type BtBbIntMapR = crate::FieldReader;
#[doc = "Field `BT_BB_INT_MAP` writer - reg_core0_bt_bb_int_map"]
pub type BtBbIntMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_bt_bb_int_map"]
    #[inline(always)]
    pub fn bt_bb_int_map(&self) -> BtBbIntMapR {
        BtBbIntMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_bt_bb_int_map"]
    #[inline(always)]
    pub fn bt_bb_int_map(&mut self) -> BtBbIntMapW<'_, BtBbIntMapSpec> {
        BtBbIntMapW::new(self, 0)
    }
}
#[doc = "bb_bt intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_bb_int_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_bb_int_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BtBbIntMapSpec;
impl crate::RegisterSpec for BtBbIntMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_bb_int_map::R`](R) reader structure"]
impl crate::Readable for BtBbIntMapSpec {}
#[doc = "`write(|w| ..)` method takes [`bt_bb_int_map::W`](W) writer structure"]
impl crate::Writable for BtBbIntMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_BB_INT_MAP to value 0"]
impl crate::Resettable for BtBbIntMapSpec {}
