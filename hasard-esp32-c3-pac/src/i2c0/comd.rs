#[doc = "Register `COMD%s` reader"]
pub type R = crate::R<ComdSpec>;
#[doc = "Register `COMD%s` writer"]
pub type W = crate::W<ComdSpec>;
#[doc = "Field `COMMAND` reader - reg_command"]
pub type CommandR = crate::FieldReader<u16>;
#[doc = "Field `COMMAND` writer - reg_command"]
pub type CommandW<'a, REG> = crate::FieldWriter<'a, REG, 14, u16>;
#[doc = "Field `COMMAND_DONE` reader - reg_command_done"]
pub type CommandDoneR = crate::BitReader;
#[doc = "Field `COMMAND_DONE` writer - reg_command_done"]
pub type CommandDoneW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:13 - reg_command"]
    #[inline(always)]
    pub fn command(&self) -> CommandR {
        CommandR::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bit 31 - reg_command_done"]
    #[inline(always)]
    pub fn command_done(&self) -> CommandDoneR {
        CommandDoneR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:13 - reg_command"]
    #[inline(always)]
    pub fn command(&mut self) -> CommandW<'_, ComdSpec> {
        CommandW::new(self, 0)
    }
    #[doc = "Bit 31 - reg_command_done"]
    #[inline(always)]
    pub fn command_done(&mut self) -> CommandDoneW<'_, ComdSpec> {
        CommandDoneW::new(self, 31)
    }
}
#[doc = "I2C_COMD%s_REG\n\nYou can [`read`](crate::Reg::read) this register and get [`comd::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`comd::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ComdSpec;
impl crate::RegisterSpec for ComdSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`comd::R`](R) reader structure"]
impl crate::Readable for ComdSpec {}
#[doc = "`write(|w| ..)` method takes [`comd::W`](W) writer structure"]
impl crate::Writable for ComdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets COMD%s to value 0"]
impl crate::Resettable for ComdSpec {}
