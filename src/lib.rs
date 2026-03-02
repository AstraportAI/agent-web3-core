//! agent-web3-core: deterministic simulation engine for blockchain transactions.
//!
//! This library provides Rust primitives to simulate ERC20 transfers, native
//! ETH movements, gas estimation, balance diffs, and risk analysis. It is
//! designed to be used within the Stellar ecosystem by the `agent-web3-api` crate.

pub mod simulation;

pub use simulation::{SimulationReport, Simulator};
