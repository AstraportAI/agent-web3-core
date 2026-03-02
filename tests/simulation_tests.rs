use agent_web3_core::{Simulator, SimulationReport};

#[test]
fn erc20_transfer_stub() {
    let sim = Simulator::new();
    let report = sim
        .simulate_erc20_transfer("0xAAA", "0xBBB", 1000)
        .expect("simulation should succeed");

    assert!(report.success);
    assert_eq!(report.risk, "low");
    assert_eq!(report.gas_estimate.unwrap(), "21000");
    assert_eq!(report.balance_diff["0xAAA"], "-1000");
    assert_eq!(report.balance_diff["0xBBB"], 1000);
}
