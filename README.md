# agent-web3-core

Rust simulation engine and smart contract primitives for Agent-Web3.

## Purpose

Provide deterministic simulation and safety analysis of blockchain transactions before execution.

## Features (MVP)

* ERC20 transfer simulation
* Native ETH transfer simulation
* Gas estimation
* Success / failure prediction
* Balance state diff

## Output

JSON simulation report:

```json
{
  "success": true,
  "gas_estimate": "...",
  "balance_diff": {...},
  "risk": "low"
}
```

## Role in Agent-Web3

Called by agent-web3-api to evaluate transactions safely.

## Status

MVP in progress.
