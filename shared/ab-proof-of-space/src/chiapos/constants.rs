// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
/// PRNG extension parameter to avoid collisions
pub(super) const PARAM_EXT: u8 = 6;
pub(super) const PARAM_M: u16 = 1 << PARAM_EXT;
pub(super) const PARAM_B: u16 = 119;
pub(super) const PARAM_C: u16 = 127;
pub(super) const PARAM_BC: u16 = PARAM_B * PARAM_C;
pub(super) const NUM_TABLES: u8 = 7;
