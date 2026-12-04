// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use subspace_core_primitives::BlockNumber;

#[test]
fn leaf_index_that_added_node_fits_block_number() {
    // Must not panic
    super::leaf_index_that_added_node(BlockNumber::MAX);
}
