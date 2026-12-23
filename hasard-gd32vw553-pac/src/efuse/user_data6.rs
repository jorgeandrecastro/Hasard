#[doc = "Register `user_data6` reader"]
pub type R = crate::R<UserData6Spec>;
#[doc = "Register `user_data6` writer"]
pub type W = crate::W<UserData6Spec>;
#[doc = "Field `userdata` reader - < EFUSE USER_DATA value"]
pub type UserdataR = crate::FieldReader<u32>;
#[doc = "Field `userdata` writer - < EFUSE USER_DATA value"]
pub type UserdataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - < EFUSE USER_DATA value"]
    #[inline(always)]
    pub fn userdata(&self) -> UserdataR {
        UserdataR::new(self.bits)
    }
}
impl W {
    #[doc = "Bits 0:31 - < EFUSE USER_DATA value"]
    #[inline(always)]
    pub fn userdata(&mut self) -> UserdataW<'_, UserData6Spec> {
        UserdataW::new(self, 0)
    }
}
#[doc = "< EFUSE user data register6\n\nYou can [`read`](crate::Reg::read) this register and get [`user_data6::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`user_data6::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct UserData6Spec;
impl crate::RegisterSpec for UserData6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`user_data6::R`](R) reader structure"]
impl crate::Readable for UserData6Spec {}
#[doc = "`write(|w| ..)` method takes [`user_data6::W`](W) writer structure"]
impl crate::Writable for UserData6Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets user_data6 to value 0"]
impl crate::Resettable for UserData6Spec {}
