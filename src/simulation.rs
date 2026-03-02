use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Possible errors produced by the simulation engine.
#[derive(Debug, Error)]
pub enum SimulationError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("execution failed")] 
    ExecutionFailed,
}

/// A JSON-able report produced after running a simulation.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationReport {
    pub success: bool,
    pub gas_estimate: Option<String>,
    pub balance_diff: serde_json::Value,
    pub risk: String,
}

/// Main simulator object; methods can be extended with more protocols.
pub struct Simulator;

impl Simulator {
    /// Construct a new simulator instance.
    pub fn new() -> Self {
        Simulator
    }

    /// Simulate a simple ERC20 transfer. This is a stub; full implementation
    /// will parse ABI and evaluate state transitions.
    pub fn simulate_erc20_transfer(
        &self,
        from: &str,
        to: &str,
        amount: u128,
    ) -> Result<SimulationReport, SimulationError> {
        if from.is_empty() || to.is_empty() {
            return Err(SimulationError::InvalidInput("address missing".into()));
        }

        // placeholder logic
        Ok(SimulationReport {
            success: true,
            gas_estimate: Some("21000".into()),
            balance_diff: serde_json::json!({
                from: format!("-{}", amount),
                to: amount,
            }),
            risk: "low".into(),
        })
    }
}
