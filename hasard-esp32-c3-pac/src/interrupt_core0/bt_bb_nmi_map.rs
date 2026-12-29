#[doc = "Register `BT_BB_NMI_MAP` reader"]
pub type R = crate::R<BtBbNmiMapSpec>;
#[doc = "Register `BT_BB_NMI_MAP` writer"]
pub type W = crate::W<BtBbNmiMapSpec>;
#[doc = "Field `BT_BB_NMI_MAP` reader - reg_core0_bt_bb_nmi_map"]
pub type BtBbNmiMapR = crate::FieldReader;
#[doc = "Field `BT_BB_NMI_MAP` writer - reg_core0_bt_bb_nmi_map"]
pub type BtBbNmiMapW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - reg_core0_bt_bb_nmi_map"]
    #[inline(always)]
    pub fn bt_bb_nmi_map(&self) -> BtBbNmiMapR {
        BtBbNmiMapR::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - reg_core0_bt_bb_nmi_map"]
    #[inline(always)]
    pub fn bt_bb_nmi_map(&mut self) -> BtBbNmiMapW<'_, BtBbNmiMapSpec> {
        BtBbNmiMapW::new(self, 0)
    }
}
#[doc = "bb_bt_nmi intr map register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_bb_nmi_map::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_bb_nmi_map::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BtBbNmiMapSpec;
impl crate::RegisterSpec for BtBbNmiMapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_bb_nmi_map::R`](R) reader structure"]
impl crate::Readable for BtBbNmiMapSpec {}
#[doc = "`write(|w| ..)` method takes [`bt_bb_nmi_map::W`](W) writer structure"]
impl crate::Writable for BtBbNmiMapSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_BB_NMI_MAP to value 0"]
impl crate::Resettable for BtBbNmiMapSpec {}
