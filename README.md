# TapFlow — Contract

> **You are in the Contract repo** — Soroban smart contracts (Rust). Sponsor vaults, allowances, and on-chain authorization live here.  
> **Not this repo?** [Backend (API)](../Backend) · [Frontend (dashboard)](../Frontend)

**TapFlow** is infrastructure for **sponsored Stellar payments**: platforms pay transaction fees so end users can move USDC without holding XLM. This repository is the **on-chain source of truth** for sponsor funds and spend permissions.

[![Rust](https://img.shields.io/badge/Rust-1.84+-000000?logo=rust)](https://www.rust-lang.org/)
[![Soroban](https://img.shields.io/badge/Soroban-SDK-7D00FF)](https://soroban.stellar.org/docs)

---

## What is TapFlow?

| | |
|---|---|
| **Problem** | Sponsoring fees requires trusted rules: who may spend sponsor XLM, how much per tx, replay safety, auditable events. |
| **Solution** | Soroban contract holds vault balances and enforces authorization; [Backend](../Backend) orchestrates; [Frontend](../Frontend) configures ops. |
| **Who it’s for** | Same integrators as the full TapFlow stack—any Stellar app that needs **invisible gas** at scale. |
| **Moat** | Production traffic through these vaults + allowance history = redeploy, re-audit, re-wire integrators to leave—not a fee-rate negotiation. |

**Three repos, one product:**

| Repo | Stack | Role |
|------|-------|------|
| [Backend](../Backend) | NestJS | Policy engine, REST API, webhooks, submit to RPC |
| [Frontend](../Frontend) | Next.js | Dashboard, API keys, sponsor monitoring |
| **Contract** (here) | Soroban | Vaults, allowances, authorize/settle, events |

Integrators **do not** call this contract directly in production—they call the Backend API, which invokes these entrypoints.

---

## What this repo does (Contract)

| On-chain primitive | Purpose |
|--------------------|---------|
| **Sponsor vault** | Holds XLM (or configured fee asset) for sponsored transactions |
| **Allowance registry** | Integrator → policy → spend caps |
| **Sponsor authorization** | Validates sponsored / fee-bump flows before submission |
| **Events** | `sponsored`, `capped`, `revoked` for indexers and compliance |
| **Admin controls** | Pause, admin rotation (extend for production governance) |

**Design principle:** Rules that change weekly stay in the Backend; **money movement and hard limits** stay on-chain.

---

## Before & after (on-chain)

**Without TapFlow contract** — Sponsor keys and limits live in ad-hoc scripts; no shared audit trail; hard to prove spend caps to compliance.

**With TapFlow contract** — Balances and authorization are verifiable on Soroban; Backend simulates against RPC; explorers + events back support tickets.

---

## Architecture

```mermaid
flowchart TB
  subgraph OffChain
    API[Backend API]
    UI[Frontend Dashboard]
  end

  subgraph Contract["Contract — this repo"]
    VAULT[Sponsor Vault]
    POL[Allowance Store]
    AUTH[Authorize]
  end

  USER[User Wallet] --> ASSET[USDC / SEP-41]
  UI --> API
  API -->|invoke| AUTH
  AUTH --> VAULT
  AUTH --> POL
  API --> RPC[Stellar RPC]
```

---

## Quick start

### Prerequisites

- [Rust](https://rustup.rs/) stable
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools) with Soroban
- Funded testnet deployer

```bash
cargo build --release
cargo test
```

### Deploy (testnet)

```bash
stellar contract build
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/tapflow_fee_sponsor.wasm \
  --source-account <DEPLOYER_SECRET> \
  --network testnet
```

Set the contract ID in Backend (`TAPFLOW_CONTRACT_ID`) and Frontend (`NEXT_PUBLIC_CONTRACT_ID`).

---

## Project structure

```
contracts/
└── tapflow-fee-sponsor/
    ├── Cargo.toml
    └── src/lib.rs
Cargo.toml
```

### Current entrypoints (boilerplate)

| Function | Status | Purpose |
|----------|--------|---------|
| `initialize(admin)` | Implemented | One-time admin |
| `admin()` | Implemented | Read admin |
| `authorize_sponsor(integrator, max_fee)` | Stub | Policy hook—extend with vault + caps |
| `version()` | Implemented | Backend compatibility check |
| `deposit` | Planned | Fund vault (documented in specs, add in code) |

---

## Responsibility split (integrator specs)

| Concern | Backend | Contract |
|---------|---------|----------|
| Per-user daily cap | ✓ policy engine | optional flag |
| Asset allowlist | ✓ | optional on-chain |
| Max fee per tx | validates | `authorize_sponsor` bound |
| Sponsor balance | reads | vault storage |
| Audit trail | DB + webhooks | events |

---

## Use cases

- **Invisible gas** — Users never acquire XLM for USDC transfers.
- **Smart accounts** — Contract wallets that cannot hold native fee token.
- **Treasury payouts** — Batch disbursements with on-chain ceilings.
- **White-label partners** — Isolated allowance namespaces per integrator.

---

## Competitive moat

| “Cheaper fees” | TapFlow (this contract) |
|----------------|-------------------------|
| Compare bps | Compare **migration cost** of vault + allowances |
| Commodity RPC | **Embedded** in checkout and treasury runbooks |

---

## Scripts

| Command | Description |
|---------|-------------|
| `cargo build --release` | Build WASM |
| `cargo test` | Unit tests |
| `stellar contract build` | CLI optimized build |
| `stellar contract invoke` | Manual testing |

---

## Security

- `admin` → cold / multisig in production.
- `cargo audit` + external review before mainnet.
- Never store user **private** keys on-chain.
- Prefer **pause** over opaque upgrades for incidents.

---

## Related repos

| Repo | When to open it |
|------|-----------------|
| [Backend](../Backend) | API, policy, submission, webhooks |
| [Frontend](../Frontend) | Configure apps; display contract ID & explorer links |

---

## License

Proprietary — TapFlow. Contract source for licensed integrators under agreement.
