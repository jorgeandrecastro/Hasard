#[doc = "Register `RETENTION_CTRL` reader"]
pub type R = crate::R<RetentionCtrlSpec>;
#[doc = "Register `RETENTION_CTRL` writer"]
pub type W = crate::W<RetentionCtrlSpec>;
#[doc = "Field `RETENTION_LINK_ADDR` reader - reg_retention_link_addr"]
pub type RetentionLinkAddrR = crate::FieldReader<u32>;
#[doc = "Field `RETENTION_LINK_ADDR` writer - reg_retention_link_addr"]
pub type RetentionLinkAddrW<'a, REG> = crate::FieldWriter<'a, REG, 27, u32>;
#[doc = "Field `NOBYPASS_CPU_ISO_RST` reader - reg_nobypass_cpu_iso_rst"]
pub type NobypassCpuIsoRstR = crate::BitReader;
#[doc = "Field `NOBYPASS_CPU_ISO_RST` writer - reg_nobypass_cpu_iso_rst"]
pub type NobypassCpuIsoRstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:26 - reg_retention_link_addr"]
    #[inline(always)]
    pub fn retention_link_addr(&self) -> RetentionLinkAddrR {
        RetentionLinkAddrR::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bit 27 - reg_nobypass_cpu_iso_rst"]
    #[inline(always)]
    pub fn nobypass_cpu_iso_rst(&self) -> NobypassCpuIsoRstR {
        NobypassCpuIsoRstR::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:26 - reg_retention_link_addr"]
    #[inline(always)]
    pub fn retention_link_addr(&mut self) -> RetentionLinkAddrW<'_, RetentionCtrlSpec> {
        RetentionLinkAddrW::new(self, 0)
    }
    #[doc = "Bit 27 - reg_nobypass_cpu_iso_rst"]
    #[inline(always)]
    pub fn nobypass_cpu_iso_rst(&mut self) -> NobypassCpuIsoRstW<'_, RetentionCtrlSpec> {
        NobypassCpuIsoRstW::new(self, 27)
    }
}
#[doc = "APB_CTRL_RETENTION_CTRL_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`retention_ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`retention_ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RetentionCtrlSpec;
impl crate::RegisterSpec for RetentionCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`retention_ctrl::R`](R) reader structure"]
impl crate::Readable for RetentionCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`retention_ctrl::W`](W) writer structure"]
impl crate::Writable for RetentionCtrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets RETENTION_CTRL to value 0"]
impl crate::Resettable for RetentionCtrlSpec {}
