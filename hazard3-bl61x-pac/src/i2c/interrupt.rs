#[doc = "Register `interrupt` reader"]
pub type R = crate::R<InterruptSpec>;
#[doc = "Register `interrupt` writer"]
pub type W = crate::W<InterruptSpec>;
#[doc = "Field `transfer_end_state` reader - Transfer ended interrupt state"]
pub use FifoErrorStateR as TransferEndStateR;
#[doc = "Field `transmit_fifo_ready_state` reader - Transmit FIFO ready interrupt state\n\n Auto cleared when data is pushed into transmit FIFO."]
pub use FifoErrorStateR as TransmitFifoReadyStateR;
#[doc = "Field `receive_fifo_ready_state` reader - Receive FIFO ready interrupt state\n\n Auto cleared when data is popped from receive FIFO."]
pub use FifoErrorStateR as ReceiveFifoReadyStateR;
#[doc = "Field `not_acknowledged_state` reader - Not-acknowledged response interrupt state"]
pub use FifoErrorStateR as NotAcknowledgedStateR;
#[doc = "Field `arbitrate_lost_state` reader - Arbitration lost interrupt state"]
pub use FifoErrorStateR as ArbitrateLostStateR;
#[doc = "Transmit or receive FIFO error interrupt state\n\n Auto cleared when FIFO overflow or underflow error flag is cleared.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptState {
    #[doc = "1: Has interrupt"]
    HasInterrupt = 1,
    #[doc = "0: No interrupt occurred"]
    NoInterrupt = 0,
}
impl From<InterruptState> for bool {
    #[inline(always)]
    fn from(variant: InterruptState) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `fifo_error_state` reader - Transmit or receive FIFO error interrupt state\n\n Auto cleared when FIFO overflow or underflow error flag is cleared."]
pub type FifoErrorStateR = crate::BitReader<InterruptState>;
impl FifoErrorStateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> InterruptState {
        match self.bits {
            true => InterruptState::HasInterrupt,
            false => InterruptState::NoInterrupt,
        }
    }
    #[doc = "Has interrupt"]
    #[inline(always)]
    pub fn is_has_interrupt(&self) -> bool {
        *self == InterruptState::HasInterrupt
    }
    #[doc = "No interrupt occurred"]
    #[inline(always)]
    pub fn is_no_interrupt(&self) -> bool {
        *self == InterruptState::NoInterrupt
    }
}
#[doc = "Field `transfer_end_mask` reader - Transfer ended interrupt mask"]
pub use FifoErrorMaskR as TransferEndMaskR;
#[doc = "Field `transmit_fifo_ready_mask` reader - Transmit FIFO ready interrupt mask"]
pub use FifoErrorMaskR as TransmitFifoReadyMaskR;
#[doc = "Field `receive_fifo_ready_mask` reader - Receive FIFO ready interrupt mask"]
pub use FifoErrorMaskR as ReceiveFifoReadyMaskR;
#[doc = "Field `not_acknowledged_mask` reader - Not-acknowledged response interrupt mask"]
pub use FifoErrorMaskR as NotAcknowledgedMaskR;
#[doc = "Field `arbitrate_lost_mask` reader - Arbitration lost interrupt mask"]
pub use FifoErrorMaskR as ArbitrateLostMaskR;
#[doc = "Field `transfer_end_mask` writer - Transfer ended interrupt mask"]
pub use FifoErrorMaskW as TransferEndMaskW;
#[doc = "Field `transmit_fifo_ready_mask` writer - Transmit FIFO ready interrupt mask"]
pub use FifoErrorMaskW as TransmitFifoReadyMaskW;
#[doc = "Field `receive_fifo_ready_mask` writer - Receive FIFO ready interrupt mask"]
pub use FifoErrorMaskW as ReceiveFifoReadyMaskW;
#[doc = "Field `not_acknowledged_mask` writer - Not-acknowledged response interrupt mask"]
pub use FifoErrorMaskW as NotAcknowledgedMaskW;
#[doc = "Field `arbitrate_lost_mask` writer - Arbitration lost interrupt mask"]
pub use FifoErrorMaskW as ArbitrateLostMaskW;
#[doc = "Transmit or receive FIFO error interrupt mask\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptMask {
    #[doc = "1: Mask interrupt"]
    Mask = 1,
    #[doc = "0: Unmask interrupt"]
    Unmask = 0,
}
impl From<InterruptMask> for bool {
    #[inline(always)]
    fn from(variant: InterruptMask) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `fifo_error_mask` reader - Transmit or receive FIFO error interrupt mask"]
pub type FifoErrorMaskR = crate::BitReader<InterruptMask>;
impl FifoErrorMaskR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> InterruptMask {
        match self.bits {
            true => InterruptMask::Mask,
            false => InterruptMask::Unmask,
        }
    }
    #[doc = "Mask interrupt"]
    #[inline(always)]
    pub fn is_mask(&self) -> bool {
        *self == InterruptMask::Mask
    }
    #[doc = "Unmask interrupt"]
    #[inline(always)]
    pub fn is_unmask(&self) -> bool {
        *self == InterruptMask::Unmask
    }
}
#[doc = "Field `fifo_error_mask` writer - Transmit or receive FIFO error interrupt mask"]
pub type FifoErrorMaskW<'a, REG> = crate::BitWriter<'a, REG, InterruptMask>;
impl<'a, REG> FifoErrorMaskW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Mask interrupt"]
    #[inline(always)]
    pub fn mask(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptMask::Mask)
    }
    #[doc = "Unmask interrupt"]
    #[inline(always)]
    pub fn unmask(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptMask::Unmask)
    }
}
#[doc = "Field `transfer_end_clear` writer - Write 1 to clear transfer ended"]
pub use ArbitrateLostClearW as TransferEndClearW;
#[doc = "Field `not_acknowledged_clear` writer - Write 1 to clear not-acknowledged response"]
pub use ArbitrateLostClearW as NotAcknowledgedClearW;
#[doc = "Write 1 to clear arbitration lost\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptClear {
    #[doc = "1: Write 1 to clear interrupt state"]
    Clear = 1,
}
impl From<InterruptClear> for bool {
    #[inline(always)]
    fn from(variant: InterruptClear) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `arbitrate_lost_clear` writer - Write 1 to clear arbitration lost"]
pub type ArbitrateLostClearW<'a, REG> = crate::BitWriter<'a, REG, InterruptClear>;
impl<'a, REG> ArbitrateLostClearW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Write 1 to clear interrupt state"]
    #[inline(always)]
    pub fn clear(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptClear::Clear)
    }
}
#[doc = "Field `transfer_end_enable` reader - Transfer ended interrupt enable"]
pub use FifoErrorEnableR as TransferEndEnableR;
#[doc = "Field `transmit_fifo_ready_enable` reader - Transmit FIFO ready interrupt enable"]
pub use FifoErrorEnableR as TransmitFifoReadyEnableR;
#[doc = "Field `receive_fifo_ready_enable` reader - Receive FIFO ready interrupt enable"]
pub use FifoErrorEnableR as ReceiveFifoReadyEnableR;
#[doc = "Field `not_acknowledged_enable` reader - Not-acknowledged response interrupt enable"]
pub use FifoErrorEnableR as NotAcknowledgedEnableR;
#[doc = "Field `arbitrate_lost_enable` reader - Arbitration lost interrupt enable"]
pub use FifoErrorEnableR as ArbitrateLostEnableR;
#[doc = "Field `transfer_end_enable` writer - Transfer ended interrupt enable"]
pub use FifoErrorEnableW as TransferEndEnableW;
#[doc = "Field `transmit_fifo_ready_enable` writer - Transmit FIFO ready interrupt enable"]
pub use FifoErrorEnableW as TransmitFifoReadyEnableW;
#[doc = "Field `receive_fifo_ready_enable` writer - Receive FIFO ready interrupt enable"]
pub use FifoErrorEnableW as ReceiveFifoReadyEnableW;
#[doc = "Field `not_acknowledged_enable` writer - Not-acknowledged response interrupt enable"]
pub use FifoErrorEnableW as NotAcknowledgedEnableW;
#[doc = "Field `arbitrate_lost_enable` writer - Arbitration lost interrupt enable"]
pub use FifoErrorEnableW as ArbitrateLostEnableW;
#[doc = "Transmit or receive FIFO error interrupt enable\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterruptEnable {
    #[doc = "1: Enable interrupt"]
    Enable = 1,
    #[doc = "0: Disable interrupt"]
    Disable = 0,
}
impl From<InterruptEnable> for bool {
    #[inline(always)]
    fn from(variant: InterruptEnable) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `fifo_error_enable` reader - Transmit or receive FIFO error interrupt enable"]
pub type FifoErrorEnableR = crate::BitReader<InterruptEnable>;
impl FifoErrorEnableR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> InterruptEnable {
        match self.bits {
            true => InterruptEnable::Enable,
            false => InterruptEnable::Disable,
        }
    }
    #[doc = "Enable interrupt"]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == InterruptEnable::Enable
    }
    #[doc = "Disable interrupt"]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == InterruptEnable::Disable
    }
}
#[doc = "Field `fifo_error_enable` writer - Transmit or receive FIFO error interrupt enable"]
pub type FifoErrorEnableW<'a, REG> = crate::BitWriter<'a, REG, InterruptEnable>;
impl<'a, REG> FifoErrorEnableW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt"]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptEnable::Enable)
    }
    #[doc = "Disable interrupt"]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(InterruptEnable::Disable)
    }
}
impl R {
    #[doc = "Bit 0 - Transfer ended interrupt state"]
    #[inline(always)]
    pub fn transfer_end_state(&self) -> TransferEndStateR {
        TransferEndStateR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Transmit FIFO ready interrupt state\n\n Auto cleared when data is pushed into transmit FIFO."]
    #[inline(always)]
    pub fn transmit_fifo_ready_state(&self) -> TransmitFifoReadyStateR {
        TransmitFifoReadyStateR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Receive FIFO ready interrupt state\n\n Auto cleared when data is popped from receive FIFO."]
    #[inline(always)]
    pub fn receive_fifo_ready_state(&self) -> ReceiveFifoReadyStateR {
        ReceiveFifoReadyStateR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Not-acknowledged response interrupt state"]
    #[inline(always)]
    pub fn not_acknowledged_state(&self) -> NotAcknowledgedStateR {
        NotAcknowledgedStateR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Arbitration lost interrupt state"]
    #[inline(always)]
    pub fn arbitrate_lost_state(&self) -> ArbitrateLostStateR {
        ArbitrateLostStateR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Transmit or receive FIFO error interrupt state\n\n Auto cleared when FIFO overflow or underflow error flag is cleared."]
    #[inline(always)]
    pub fn fifo_error_state(&self) -> FifoErrorStateR {
        FifoErrorStateR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Transfer ended interrupt mask"]
    #[inline(always)]
    pub fn transfer_end_mask(&self) -> TransferEndMaskR {
        TransferEndMaskR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Transmit FIFO ready interrupt mask"]
    #[inline(always)]
    pub fn transmit_fifo_ready_mask(&self) -> TransmitFifoReadyMaskR {
        TransmitFifoReadyMaskR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Receive FIFO ready interrupt mask"]
    #[inline(always)]
    pub fn receive_fifo_ready_mask(&self) -> ReceiveFifoReadyMaskR {
        ReceiveFifoReadyMaskR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Not-acknowledged response interrupt mask"]
    #[inline(always)]
    pub fn not_acknowledged_mask(&self) -> NotAcknowledgedMaskR {
        NotAcknowledgedMaskR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Arbitration lost interrupt mask"]
    #[inline(always)]
    pub fn arbitrate_lost_mask(&self) -> ArbitrateLostMaskR {
        ArbitrateLostMaskR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Transmit or receive FIFO error interrupt mask"]
    #[inline(always)]
    pub fn fifo_error_mask(&self) -> FifoErrorMaskR {
        FifoErrorMaskR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 24 - Transfer ended interrupt enable"]
    #[inline(always)]
    pub fn transfer_end_enable(&self) -> TransferEndEnableR {
        TransferEndEnableR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Transmit FIFO ready interrupt enable"]
    #[inline(always)]
    pub fn transmit_fifo_ready_enable(&self) -> TransmitFifoReadyEnableR {
        TransmitFifoReadyEnableR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Receive FIFO ready interrupt enable"]
    #[inline(always)]
    pub fn receive_fifo_ready_enable(&self) -> ReceiveFifoReadyEnableR {
        ReceiveFifoReadyEnableR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Not-acknowledged response interrupt enable"]
    #[inline(always)]
    pub fn not_acknowledged_enable(&self) -> NotAcknowledgedEnableR {
        NotAcknowledgedEnableR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Arbitration lost interrupt enable"]
    #[inline(always)]
    pub fn arbitrate_lost_enable(&self) -> ArbitrateLostEnableR {
        ArbitrateLostEnableR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Transmit or receive FIFO error interrupt enable"]
    #[inline(always)]
    pub fn fifo_error_enable(&self) -> FifoErrorEnableR {
        FifoErrorEnableR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 8 - Transfer ended interrupt mask"]
    #[inline(always)]
    pub fn transfer_end_mask(&mut self) -> TransferEndMaskW<'_, InterruptSpec> {
        TransferEndMaskW::new(self, 8)
    }
    #[doc = "Bit 9 - Transmit FIFO ready interrupt mask"]
    #[inline(always)]
    pub fn transmit_fifo_ready_mask(&mut self) -> TransmitFifoReadyMaskW<'_, InterruptSpec> {
        TransmitFifoReadyMaskW::new(self, 9)
    }
    #[doc = "Bit 10 - Receive FIFO ready interrupt mask"]
    #[inline(always)]
    pub fn receive_fifo_ready_mask(&mut self) -> ReceiveFifoReadyMaskW<'_, InterruptSpec> {
        ReceiveFifoReadyMaskW::new(self, 10)
    }
    #[doc = "Bit 11 - Not-acknowledged response interrupt mask"]
    #[inline(always)]
    pub fn not_acknowledged_mask(&mut self) -> NotAcknowledgedMaskW<'_, InterruptSpec> {
        NotAcknowledgedMaskW::new(self, 11)
    }
    #[doc = "Bit 12 - Arbitration lost interrupt mask"]
    #[inline(always)]
    pub fn arbitrate_lost_mask(&mut self) -> ArbitrateLostMaskW<'_, InterruptSpec> {
        ArbitrateLostMaskW::new(self, 12)
    }
    #[doc = "Bit 13 - Transmit or receive FIFO error interrupt mask"]
    #[inline(always)]
    pub fn fifo_error_mask(&mut self) -> FifoErrorMaskW<'_, InterruptSpec> {
        FifoErrorMaskW::new(self, 13)
    }
    #[doc = "Bit 16 - Write 1 to clear transfer ended"]
    #[inline(always)]
    pub fn transfer_end_clear(&mut self) -> TransferEndClearW<'_, InterruptSpec> {
        TransferEndClearW::new(self, 16)
    }
    #[doc = "Bit 19 - Write 1 to clear not-acknowledged response"]
    #[inline(always)]
    pub fn not_acknowledged_clear(&mut self) -> NotAcknowledgedClearW<'_, InterruptSpec> {
        NotAcknowledgedClearW::new(self, 19)
    }
    #[doc = "Bit 20 - Write 1 to clear arbitration lost"]
    #[inline(always)]
    pub fn arbitrate_lost_clear(&mut self) -> ArbitrateLostClearW<'_, InterruptSpec> {
        ArbitrateLostClearW::new(self, 20)
    }
    #[doc = "Bit 24 - Transfer ended interrupt enable"]
    #[inline(always)]
    pub fn transfer_end_enable(&mut self) -> TransferEndEnableW<'_, InterruptSpec> {
        TransferEndEnableW::new(self, 24)
    }
    #[doc = "Bit 25 - Transmit FIFO ready interrupt enable"]
    #[inline(always)]
    pub fn transmit_fifo_ready_enable(&mut self) -> TransmitFifoReadyEnableW<'_, InterruptSpec> {
        TransmitFifoReadyEnableW::new(self, 25)
    }
    #[doc = "Bit 26 - Receive FIFO ready interrupt enable"]
    #[inline(always)]
    pub fn receive_fifo_ready_enable(&mut self) -> ReceiveFifoReadyEnableW<'_, InterruptSpec> {
        ReceiveFifoReadyEnableW::new(self, 26)
    }
    #[doc = "Bit 27 - Not-acknowledged response interrupt enable"]
    #[inline(always)]
    pub fn not_acknowledged_enable(&mut self) -> NotAcknowledgedEnableW<'_, InterruptSpec> {
        NotAcknowledgedEnableW::new(self, 27)
    }
    #[doc = "Bit 28 - Arbitration lost interrupt enable"]
    #[inline(always)]
    pub fn arbitrate_lost_enable(&mut self) -> ArbitrateLostEnableW<'_, InterruptSpec> {
        ArbitrateLostEnableW::new(self, 28)
    }
    #[doc = "Bit 29 - Transmit or receive FIFO error interrupt enable"]
    #[inline(always)]
    pub fn fifo_error_enable(&mut self) -> FifoErrorEnableW<'_, InterruptSpec> {
        FifoErrorEnableW::new(self, 29)
    }
}
#[doc = "Interrupt enables, states and masks\n\nYou can [`read`](crate::Reg::read) this register and get [`interrupt::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`interrupt::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InterruptSpec;
impl crate::RegisterSpec for InterruptSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`interrupt::R`](R) reader structure"]
impl crate::Readable for InterruptSpec {}
#[doc = "`write(|w| ..)` method takes [`interrupt::W`](W) writer structure"]
impl crate::Writable for InterruptSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets interrupt to value 0x3f00_3f00"]
impl crate::Resettable for InterruptSpec {
    const RESET_VALUE: u32 = 0x3f00_3f00;
}
