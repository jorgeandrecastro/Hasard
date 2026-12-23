#[doc = "Register `intf` reader"]
pub type R = crate::R<IntfSpec>;
#[doc = "Register `intf` writer"]
pub type W = crate::W<IntfSpec>;
#[doc = "Field `iintf` reader - < IN FIFO interrupt flag"]
pub type IintfR = crate::BitReader;
#[doc = "Field `iintf` writer - < IN FIFO interrupt flag"]
pub type IintfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ointf` reader - < OUT FIFO interrupt flag"]
pub type OintfR = crate::BitReader;
#[doc = "Field `ointf` writer - < OUT FIFO interrupt flag"]
pub type OintfW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - < IN FIFO interrupt flag"]
    #[inline(always)]
    pub fn iintf(&self) -> IintfR {
        IintfR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - < OUT FIFO interrupt flag"]
    #[inline(always)]
    pub fn ointf(&self) -> OintfR {
        OintfR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - < IN FIFO interrupt flag"]
    #[inline(always)]
    pub fn iintf(&mut self) -> IintfW<'_, IntfSpec> {
        IintfW::new(self, 0)
    }
    #[doc = "Bit 1 - < OUT FIFO interrupt flag"]
    #[inline(always)]
    pub fn ointf(&mut self) -> OintfW<'_, IntfSpec> {
        OintfW::new(self, 1)
    }
}
#[doc = "< interrupt flag register\n\nYou can [`read`](crate::Reg::read) this register and get [`intf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`intf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IntfSpec;
impl crate::RegisterSpec for IntfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`intf::R`](R) reader structure"]
impl crate::Readable for IntfSpec {}
#[doc = "`write(|w| ..)` method takes [`intf::W`](W) writer structure"]
impl crate::Writable for IntfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets intf to value 0"]
impl crate::Resettable for IntfSpec {}
