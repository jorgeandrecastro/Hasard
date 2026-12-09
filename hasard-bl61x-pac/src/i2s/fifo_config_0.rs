#[doc = "Register `fifo_config_0` reader"]
pub type R = crate::R<FifoConfig0Spec>;
#[doc = "Register `fifo_config_0` writer"]
pub type W = crate::W<FifoConfig0Spec>;
#[doc = "Field `transmit_dma` reader - Enable signal of transmit DMA interface"]
pub use ReceiveDmaR as TransmitDmaR;
#[doc = "Field `transmit_dma` writer - Enable signal of transmit DMA interface"]
pub use ReceiveDmaW as TransmitDmaW;
#[doc = "Enable signal of receive DMA interface\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DmaEnable {
    #[doc = "1: Enable DMA interface"]
    Enable = 1,
    #[doc = "0: Disable DMA interface"]
    Disable = 0,
}
impl From<DmaEnable> for bool {
    #[inline(always)]
    fn from(variant: DmaEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `receive_dma` reader - Enable signal of receive DMA interface"]
pub type ReceiveDmaR = crate::BitReader<DmaEnable>;
impl ReceiveDmaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DmaEnable {
        match self.bits {
            true => DmaEnable::Enable,
            false => DmaEnable::Disable,
        }
    }
    #[doc = "Enable DMA interface"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == DmaEnable::Enable
    }
    #[doc = "Disable DMA interface"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == DmaEnable::Disable
    }
}
#[doc = "Field `receive_dma` writer - Enable signal of receive DMA interface"]
pub type ReceiveDmaW<'a, REG> = crate::BitWriter<'a, REG, DmaEnable>;
impl<'a, REG> ReceiveDmaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable DMA interface"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(DmaEnable::Enable)
    }
    #[doc = "Disable DMA interface"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(DmaEnable::Disable)
    }
}
#[doc = "Field `transmit_clear` writer - Clears transmit FIFO overflow and underflow flags"]
pub use ReceiveClearW as TransmitClearW;
#[doc = "Clears receive FIFO overflow and underflow flags\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagClear {
    #[doc = "1: Write 1 to clear fifo flags"]
    Clear = 1,
}
impl From<FlagClear> for bool {
    #[inline(always)]
    fn from(variant: FlagClear) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `receive_clear` writer - Clears receive FIFO overflow and underflow flags"]
pub type ReceiveClearW<'a, REG> = crate::BitWriter<'a, REG, FlagClear>;
impl<'a, REG> ReceiveClearW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Write 1 to clear fifo flags"]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(FlagClear::Clear)
    }
}
#[doc = "Field `transmit_overflow` reader - Transmit FIFO overflow flag\n\n Can be cleared using `transmit_clear`."]
pub use ReceiveOverflowR as TransmitOverflowR;
#[doc = "Field `transmit_underflow` reader - Transmit FIFO underflow flag\n\n Can be cleared using `transmit_clear`."]
pub use ReceiveUnderflowR as TransmitUnderflowR;
#[doc = "Receive FIFO overflow flag\n\n Can be cleared using `receive_clear`.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HasOverflow {
    #[doc = "0: No FIFO buffer overflow"]
    NotOverflow = 0,
    #[doc = "1: Has FIFO buffer overflow"]
    Overflow = 1,
}
impl From<HasOverflow> for bool {
    #[inline(always)]
    fn from(variant: HasOverflow) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `receive_overflow` reader - Receive FIFO overflow flag\n\n Can be cleared using `receive_clear`."]
pub type ReceiveOverflowR = crate::BitReader<HasOverflow>;
impl ReceiveOverflowR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> HasOverflow {
        match self.bits {
            false => HasOverflow::NotOverflow,
            true => HasOverflow::Overflow,
        }
    }
    #[doc = "No FIFO buffer overflow"]
    #[inline(always)]
    pub fn is_not_overflow(&self) -> bool {
        *self == HasOverflow::NotOverflow
    }
    #[doc = "Has FIFO buffer overflow"]
    #[inline(always)]
    pub fn is_overflow(&self) -> bool {
        *self == HasOverflow::Overflow
    }
}
#[doc = "Receive FIFO underflow flag\n\n Can be cleared using `receive_clear`.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HasUnderflow {
    #[doc = "0: No FIFO buffer underflow"]
    NotUnderflow = 0,
    #[doc = "1: Has FIFO buffer underflow"]
    Underflow = 1,
}
impl From<HasUnderflow> for bool {
    #[inline(always)]
    fn from(variant: HasUnderflow) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `receive_underflow` reader - Receive FIFO underflow flag\n\n Can be cleared using `receive_clear`."]
pub type ReceiveUnderflowR = crate::BitReader<HasUnderflow>;
impl ReceiveUnderflowR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> HasUnderflow {
        match self.bits {
            false => HasUnderflow::NotUnderflow,
            true => HasUnderflow::Underflow,
        }
    }
    #[doc = "No FIFO buffer underflow"]
    #[inline(always)]
    pub fn is_not_underflow(&self) -> bool {
        *self == HasUnderflow::NotUnderflow
    }
    #[doc = "Has FIFO buffer underflow"]
    #[inline(always)]
    pub fn is_underflow(&self) -> bool {
        *self == HasUnderflow::Underflow
    }
}
#[doc = "Field `merge_left_right` reader - "]
pub type MergeLeftRightR = crate::BitReader;
#[doc = "Field `merge_left_right` writer - "]
pub type MergeLeftRightW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `swap_left_right` reader - "]
pub type SwapLeftRightR = crate::BitReader;
#[doc = "Field `swap_left_right` writer - "]
pub type SwapLeftRightW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `left_justified` reader - "]
pub type LeftJustifiedR = crate::BitReader;
#[doc = "Field `left_justified` writer - "]
pub type LeftJustifiedW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Enable signal of transmit DMA interface"]
    #[inline(always)]
    pub fn transmit_dma(&self) -> TransmitDmaR {
        TransmitDmaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Enable signal of receive DMA interface"]
    #[inline(always)]
    pub fn receive_dma(&self) -> ReceiveDmaR {
        ReceiveDmaR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - Transmit FIFO overflow flag\n\n Can be cleared using `transmit_clear`."]
    #[inline(always)]
    pub fn transmit_overflow(&self) -> TransmitOverflowR {
        TransmitOverflowR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Transmit FIFO underflow flag\n\n Can be cleared using `transmit_clear`."]
    #[inline(always)]
    pub fn transmit_underflow(&self) -> TransmitUnderflowR {
        TransmitUnderflowR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Receive FIFO overflow flag\n\n Can be cleared using `receive_clear`."]
    #[inline(always)]
    pub fn receive_overflow(&self) -> ReceiveOverflowR {
        ReceiveOverflowR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Receive FIFO underflow flag\n\n Can be cleared using `receive_clear`."]
    #[inline(always)]
    pub fn receive_underflow(&self) -> ReceiveUnderflowR {
        ReceiveUnderflowR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn merge_left_right(&self) -> MergeLeftRightR {
        MergeLeftRightR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn swap_left_right(&self) -> SwapLeftRightR {
        SwapLeftRightR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn left_justified(&self) -> LeftJustifiedR {
        LeftJustifiedR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Enable signal of transmit DMA interface"]
    #[inline(always)]
    pub fn transmit_dma(&mut self) -> TransmitDmaW<'_, FifoConfig0Spec> {
        TransmitDmaW::new(self, 0)
    }
    #[doc = "Bit 1 - Enable signal of receive DMA interface"]
    #[inline(always)]
    pub fn receive_dma(&mut self) -> ReceiveDmaW<'_, FifoConfig0Spec> {
        ReceiveDmaW::new(self, 1)
    }
    #[doc = "Bit 2 - Clears transmit FIFO overflow and underflow flags"]
    #[inline(always)]
    pub fn transmit_clear(&mut self) -> TransmitClearW<'_, FifoConfig0Spec> {
        TransmitClearW::new(self, 2)
    }
    #[doc = "Bit 3 - Clears receive FIFO overflow and underflow flags"]
    #[inline(always)]
    pub fn receive_clear(&mut self) -> ReceiveClearW<'_, FifoConfig0Spec> {
        ReceiveClearW::new(self, 3)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn merge_left_right(&mut self) -> MergeLeftRightW<'_, FifoConfig0Spec> {
        MergeLeftRightW::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn swap_left_right(&mut self) -> SwapLeftRightW<'_, FifoConfig0Spec> {
        SwapLeftRightW::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn left_justified(&mut self) -> LeftJustifiedW<'_, FifoConfig0Spec> {
        LeftJustifiedW::new(self, 10)
    }
}
#[doc = "FIFO configuration register 0\n\nYou can [`read`](crate::Reg::read) this register and get [`fifo_config_0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fifo_config_0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifoConfig0Spec;
impl crate::RegisterSpec for FifoConfig0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifo_config_0::R`](R) reader structure"]
impl crate::Readable for FifoConfig0Spec {}
#[doc = "`write(|w| ..)` method takes [`fifo_config_0::W`](W) writer structure"]
impl crate::Writable for FifoConfig0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets fifo_config_0 to value 0"]
impl crate::Resettable for FifoConfig0Spec {}
