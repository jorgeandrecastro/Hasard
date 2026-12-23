#[doc = "Register `irmp` reader"]
pub type R = crate::R<IrmpSpec>;
#[doc = "Register `irmp` writer"]
pub type W = crate::W<IrmpSpec>;
#[doc = "Field `ci3_rmp` reader - < channel 3 input remap"]
pub type Ci3RmpR = crate::FieldReader;
#[doc = "Field `ci3_rmp` writer - < channel 3 input remap"]
pub type Ci3RmpW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 10:11 - < channel 3 input remap"]
    #[inline(always)]
    pub fn ci3_rmp(&self) -> Ci3RmpR {
        Ci3RmpR::new(((self.bits >> 10) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 10:11 - < channel 3 input remap"]
    #[inline(always)]
    pub fn ci3_rmp(&mut self) -> Ci3RmpW<'_, IrmpSpec> {
        Ci3RmpW::new(self, 10)
    }
}
#[doc = "< TIMER channel input remap register\n\nYou can [`read`](crate::Reg::read) this register and get [`irmp::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`irmp::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrmpSpec;
impl crate::RegisterSpec for IrmpSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irmp::R`](R) reader structure"]
impl crate::Readable for IrmpSpec {}
#[doc = "`write(|w| ..)` method takes [`irmp::W`](W) writer structure"]
impl crate::Writable for IrmpSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets irmp to value 0"]
impl crate::Resettable for IrmpSpec {}
