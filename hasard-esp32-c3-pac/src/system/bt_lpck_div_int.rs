#[doc = "Register `BT_LPCK_DIV_INT` reader"]
pub type R = crate::R<BtLpckDivIntSpec>;
#[doc = "Register `BT_LPCK_DIV_INT` writer"]
pub type W = crate::W<BtLpckDivIntSpec>;
#[doc = "Field `BT_LPCK_DIV_NUM` reader - reg_bt_lpck_div_num"]
pub type BtLpckDivNumR = crate::FieldReader<u16>;
#[doc = "Field `BT_LPCK_DIV_NUM` writer - reg_bt_lpck_div_num"]
pub type BtLpckDivNumW<'a, REG> = crate::FieldWriter<'a, REG, 12, u16>;
impl R {
    #[doc = "Bits 0:11 - reg_bt_lpck_div_num"]
    #[inline(always)]
    pub fn bt_lpck_div_num(&self) -> BtLpckDivNumR {
        BtLpckDivNumR::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:11 - reg_bt_lpck_div_num"]
    #[inline(always)]
    pub fn bt_lpck_div_num(&mut self) -> BtLpckDivNumW<'_, BtLpckDivIntSpec> {
        BtLpckDivNumW::new(self, 0)
    }
}
#[doc = "clock config register\n\nYou can [`read`](crate::Reg::read) this register and get [`bt_lpck_div_int::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bt_lpck_div_int::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BtLpckDivIntSpec;
impl crate::RegisterSpec for BtLpckDivIntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bt_lpck_div_int::R`](R) reader structure"]
impl crate::Readable for BtLpckDivIntSpec {}
#[doc = "`write(|w| ..)` method takes [`bt_lpck_div_int::W`](W) writer structure"]
impl crate::Writable for BtLpckDivIntSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BT_LPCK_DIV_INT to value 0xff"]
impl crate::Resettable for BtLpckDivIntSpec {
    const RESET_VALUE: u32 = 0xff;
}
