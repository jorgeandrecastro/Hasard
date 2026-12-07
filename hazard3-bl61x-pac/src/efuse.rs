#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    todo: Todo,
}
impl RegisterBlock {
    #[doc = "0x00 - ??"]
    #[inline(always)]
    pub const fn todo(&self) -> &Todo {
        &self.todo
    }
}
#[doc = "todo (rw) register accessor: ??\n\nYou can [`read`](crate::Reg::read) this register and get [`todo::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`todo::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@todo`] module"]
#[doc(alias = "todo")]
pub type Todo = crate::Reg<todo::TodoSpec>;
#[doc = "??"]
pub mod todo;
