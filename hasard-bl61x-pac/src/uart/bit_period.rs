#[doc = "Register `bit_period` reader"]
pub type R = crate::R<BitPeriodSpec>;
#[doc = "Register `bit_period` writer"]
pub type W = crate::W<BitPeriodSpec>;
#[doc = "Field `transmit` reader - Period of each transmit bit\n\n Add 1 to this value and divide by clock to get transmit baudrate."]
pub type TransmitR = crate::FieldReader<u16>;
#[doc = "Field `transmit` writer - Period of each transmit bit\n\n Add 1 to this value and divide by clock to get transmit baudrate."]
pub type TransmitW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `receive` reader - Period of each receive bit\n\n Add 1 to this value and divide by clock to get receive baudrate."]
pub type ReceiveR = crate::FieldReader<u16>;
#[doc = "Field `receive` writer - Period of each receive bit\n\n Add 1 to this value and divide by clock to get receive baudrate."]
pub type ReceiveW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Period of each transmit bit\n\n Add 1 to this value and divide by clock to get transmit baudrate."]
    #[inline(always)]
    pub fn transmit(&self) -> TransmitR {
        TransmitR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Period of each receive bit\n\n Add 1 to this value and divide by clock to get receive baudrate."]
    #[inline(always)]
    pub fn receive(&self) -> ReceiveR {
        ReceiveR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Period of each transmit bit\n\n Add 1 to this value and divide by clock to get transmit baudrate."]
    #[inline(always)]
    pub fn transmit(&mut self) -> TransmitW<'_, BitPeriodSpec> {
        TransmitW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Period of each receive bit\n\n Add 1 to this value and divide by clock to get receive baudrate."]
    #[inline(always)]
    pub fn receive(&mut self) -> ReceiveW<'_, BitPeriodSpec> {
        ReceiveW::new(self, 16)
    }
}
#[doc = "Bit period control register\n\nYou can [`read`](crate::Reg::read) this register and get [`bit_period::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bit_period::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BitPeriodSpec;
impl crate::RegisterSpec for BitPeriodSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bit_period::R`](R) reader structure"]
impl crate::Readable for BitPeriodSpec {}
#[doc = "`write(|w| ..)` method takes [`bit_period::W`](W) writer structure"]
impl crate::Writable for BitPeriodSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets bit_period to value 0x00ff_00ff"]
impl crate::Resettable for BitPeriodSpec {
    const RESET_VALUE: u32 = 0x00ff_00ff;
}
