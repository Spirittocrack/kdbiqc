#![warn(rust_2018_idioms)]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh

pub mod provider;
pub(crate) mod rpc;
mod service;

pub use rpc::DefaultEthConfig;
pub use service::EthConfiguration;
