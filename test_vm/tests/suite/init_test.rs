use fil_actors_integration_tests::tests::{
    payment_channel_creation_forbidden_test, placeholder_deploy_test,
};
use fil_actors_runtime::test_blockstores::MemoryBlockstore;
use test_vm::TestVM;

#[test]
fn placeholder_deploy() {
    let store = MemoryBlockstore::new();
    let v = TestVM::new_with_singletons(store);

    placeholder_deploy_test(&v);
}

#[test]
fn payment_channel_creation_forbidden() {
    let store = MemoryBlockstore::new();
    let v = TestVM::new_with_singletons(store);

    payment_channel_creation_forbidden_test(&v);
}
