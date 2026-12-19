# AgentPay Escrow

**Pay AI agents only after the work is delivered — escrow on Stellar Soroban.**

Built for Stellar Hacks: Full Orbit (deadline 29 Dec 2026). Agent payments today mostly mean agents *buying* APIs (x402 paywalls). AgentPay Escrow covers the other side: an agent as a *worker who gets paid*. A payer locks funds with a task hash and a deadline; the agent submits a deliverable hash; the payer releases, refunds after the deadline if nothing was delivered, or the agent claims after a 1-hour review window if the payer goes silent. No admin can move escrowed funds.

## Live on Stellar testnet

- Contract: `CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D`
  ([explorer](https://stellar.expert/explorer/testnet/contract/CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D))
- Proven on-chain cycle: create escrow → submit delivery → release (agent paid 1 XLM), and create → refund after deadline.
- Full transaction hashes and verification: [docs/TESTNET-PROOF.md](docs/TESTNET-PROOF.md)

## How to run

Demo UI (no build step, no wallet needed):

```bash
cd frontend && python3 -m http.server 8000
# open http://localhost:8000
```

The UI runs in clearly-labeled demo mode (local state) and reads the real testnet contract ID and proof transactions from `frontend/config.json`.

Contract tests:

```bash
cd contracts/agentpay-escrow && cargo test
```

Deploy your own testnet instance: see [contracts/README.md](contracts/README.md) and `scripts/deploy-testnet.sh` (Friendbot-funded testnet keys only).

## How it works

1. `create_escrow(payer, agent, amount, deadline, task_hash)` — pulls SEP-41 tokens (XLM SAC on testnet; token-agnostic, USDC-ready) into the contract.
2. `submit_delivery(id, deliverable_hash)` — agent records proof of work on-chain.
3. `release(id)` — payer pays the agent. `refund(id)` — payer reclaims after deadline with no delivery. `claim(id)` — agent collects after delivery + 1-hour review window if the payer is silent.
4. `get_escrow(id)`, `escrow_count()`, `admin()`, `token()` — read state. Events on every transition.

## Honest status / what is mocked

- ✅ Contract deployed and exercised on Stellar testnet (create/delivery/release/refund txs in docs/TESTNET-PROOF.md); 5 unit tests pass, including `claim` after review window.
- ⚠️ `claim` was not run on-chain (1-hour window); it is unit-tested only.
- ⚠️ Frontend is demo-mode local state, not yet wired to wallet signing (Freighter) — contract ID and proof txs shown are real.
- Roadmap: x402 paywall integration, Blend yield on idle escrow, smart-account delegation, USDC mainnet.

## Layout

- `contracts/agentpay-escrow/` — Soroban contract (Rust, soroban-sdk 30.1.0)
- `frontend/` — static demo UI (vanilla HTML/CSS/JS)
- `scripts/` — testnet deploy script + local RPC relay helper
- `docs/` — product brief, testnet proof, demo script, submission draft
