use core::marker::PhantomData;

struct Generic<T>(PhantomData<T>);

hazard3_hal_internal::impl_peripheral!(Generic<T>);

#[test]
fn generic_peripheral_resolves_trait_without_import() {
    fn assert_peripheral<T: hazard3_hal_internal::PeripheralType>() {}
    assert_peripheral::<Generic<u8>>();
}
