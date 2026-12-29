#[doc = "Register `SCL_STRETCH_CONF` reader"]
pub type R = crate::R<SclStretchConfSpec>;
#[doc = "Register `SCL_STRETCH_CONF` writer"]
pub type W = crate::W<SclStretchConfSpec>;
#[doc = "Field `STRETCH_PROTECT_NUM` reader - reg_stretch_protect_num"]
pub type StretchProtectNumR = crate::FieldReader<u16>;
#[doc = "Field `STRETCH_PROTECT_NUM` writer - reg_stretch_protect_num"]
pub type StretchProtectNumW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
#[doc = "Field `SLAVE_SCL_STRETCH_EN` reader - reg_slave_scl_stretch_en"]
pub type SlaveSclStretchEnR = crate::BitReader;
#[doc = "Field `SLAVE_SCL_STRETCH_EN` writer - reg_slave_scl_stretch_en"]
pub type SlaveSclStretchEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLAVE_SCL_STRETCH_CLR` writer - reg_slave_scl_stretch_clr"]
pub type SlaveSclStretchClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLAVE_BYTE_ACK_CTL_EN` reader - reg_slave_byte_ack_ctl_en"]
pub type SlaveByteAckCtlEnR = crate::BitReader;
#[doc = "Field `SLAVE_BYTE_ACK_CTL_EN` writer - reg_slave_byte_ack_ctl_en"]
pub type SlaveByteAckCtlEnW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SLAVE_BYTE_ACK_LVL` reader - reg_slave_byte_ack_lvl"]
pub type SlaveByteAckLvlR = crate::BitReader;
#[doc = "Field `SLAVE_BYTE_ACK_LVL` writer - reg_slave_byte_ack_lvl"]
pub type SlaveByteAckLvlW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:9 - reg_stretch_protect_num"]
    #[inline(always)]
    pub fn stretch_protect_num(&self) -> StretchProtectNumR {
        StretchProtectNumR::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 10 - reg_slave_scl_stretch_en"]
    #[inline(always)]
    pub fn slave_scl_stretch_en(&self) -> SlaveSclStretchEnR {
        SlaveSclStretchEnR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_slave_byte_ack_ctl_en"]
    #[inline(always)]
    pub fn slave_byte_ack_ctl_en(&self) -> SlaveByteAckCtlEnR {
        SlaveByteAckCtlEnR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_slave_byte_ack_lvl"]
    #[inline(always)]
    pub fn slave_byte_ack_lvl(&self) -> SlaveByteAckLvlR {
        SlaveByteAckLvlR::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:9 - reg_stretch_protect_num"]
    #[inline(always)]
    pub fn stretch_protect_num(&mut self) -> StretchProtectNumW<'_, SclStretchConfSpec> {
        StretchProtectNumW::new(self, 0)
    }
    #[doc = "Bit 10 - reg_slave_scl_stretch_en"]
    #[inline(always)]
    pub fn slave_scl_stretch_en(&mut self) -> SlaveSclStretchEnW<'_, SclStretchConfSpec> {
        SlaveSclStretchEnW::new(self, 10)
    }
    #[doc = "Bit 11 - reg_slave_scl_stretch_clr"]
    #[inline(always)]
    pub fn slave_scl_stretch_clr(&mut self) -> SlaveSclStretchClrW<'_, SclStretchConfSpec> {
        SlaveSclStretchClrW::new(self, 11)
    }
    #[doc = "Bit 12 - reg_slave_byte_ack_ctl_en"]
    #[inline(always)]
    pub fn slave_byte_ack_ctl_en(&mut self) -> SlaveByteAckCtlEnW<'_, SclStretchConfSpec> {
        SlaveByteAckCtlEnW::new(self, 12)
    }
    #[doc = "Bit 13 - reg_slave_byte_ack_lvl"]
    #[inline(always)]
    pub fn slave_byte_ack_lvl(&mut self) -> SlaveByteAckLvlW<'_, SclStretchConfSpec> {
        SlaveByteAckLvlW::new(self, 13)
    }
}
#[doc = "I2C_SCL_STRETCH_CONF_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`scl_stretch_conf::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`scl_stretch_conf::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SclStretchConfSpec;
impl crate::RegisterSpec for SclStretchConfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`scl_stretch_conf::R`](R) reader structure"]
impl crate::Readable for SclStretchConfSpec {}
#[doc = "`write(|w| ..)` method takes [`scl_stretch_conf::W`](W) writer structure"]
impl crate::Writable for SclStretchConfSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets SCL_STRETCH_CONF to value 0"]
impl crate::Resettable for SclStretchConfSpec {}
