# DoraHacks Submission Draft — Stellar Hacks: Full Orbit

> Siap copy-paste ke DoraHacks kecuali 2 hal yang hanya Ratna bisa isi:
> URL repo publik (setelah push) dan URL video demo. Re-check halaman
> rules resmi sebelum submit.
> Deadline: **29 Dec 2026, 12:00 PST (20:00 UTC / 30 Dec 03:00 WIB)**.
> Internal target: submit by 28 Dec 2026.

---

## Project name

AgentPay Escrow

## Tagline (one line)

Pay AI agents for finished work: funds unlock on delivery, refund on
deadline — no trust, no intermediary, settled on Stellar.

## Description

Paying an AI agent (or a remote freelancer) is a trust deadlock. Pay
upfront and the payer risks the agent disappearing; pay afterwards and
the agent risks never being paid. x402 solved agents *buying* API calls;
AgentPay Escrow covers the other direction — an agent *getting paid* for
a completed task.

The payer locks funds in a Soroban escrow contract together with a
SHA-256 hash of the task description and a deadline. Only the hash goes
on-chain, so the task itself stays private. When the agent finishes, it
submits a hash of the deliverable. Then exactly one of three things can
happen, enforced by the contract, not by either party's goodwill:

1. **Release** — the payer approves and the agent is paid.
2. **Refund** — the deadline passes with no delivery and the payer
   recovers the full amount.
3. **Claim** — the payer stays silent past a review window after
   delivery and the agent claims payment.

No admin can move escrowed funds, no outcome leaves money stuck forever,
and every transition emits an on-chain event. The contract is
token-agnostic (any SEP-41 / Stellar Asset Contract token); the testnet
demo defaults to native XLM so anyone can try it with Friendbot funds,
and the same deployment pattern works for USDC/EURC.

## Who it's for

Individuals and small teams hiring AI agents or remote freelancers for
discrete tasks — research, code, content, data work — who want
stablecoin/XLM payment without a platform intermediary. Secondarily,
agent builders who want to get paid without needing platform reputation.

## How it works / architecture

- **Soroban contract (Rust, one contract, testnet):** `create_escrow`,
  `submit_delivery`, `release`, `refund`, `claim`, `get_escrow`,
  `escrow_count`. Four-state machine (`Funded → Delivered →
  Released/Refunded`), role-checked authorization, clear error enum,
  events per transition, unit tests for every valid transition and
  rejection path.
- **Static frontend (vanilla HTML/CSS/JS, no build step):** create
  escrow with live task-hash preview, escrow list with contextual
  Release/Refund/Submit-delivery/Claim actions, totals, and a testnet
  proof panel linking the contract and sample transactions on the
  explorer.
- **No backend, no mainnet funds, no secrets in the repo.**

## What's real vs. mocked (honest status)

- **Real:** the Soroban contract deployed on Stellar Testnet, with
  on-chain create/release/refund transactions linked below; the full
  state machine and its unit tests; the static frontend UI.
- **Mocked / local:** the frontend currently runs in a clearly labelled
  local demo mode (browser `localStorage`, no wallet) so judges can
  click through the full lifecycle instantly. On-chain proof comes from
  the deployed contract and its testnet transactions, linked in the
  proof panel and below. Browser wallet signing (Freighter) is the next
  integration step, not part of this MVP.
- **Off-chain by design:** the task and deliverable themselves; only
  their hashes are committed on-chain. The contract does not judge
  quality — the payer does, before releasing.
- **Not included:** dispute arbitration, milestone/partial release,
  platform fees, Blend yield, x402 payments, smart accounts/passkeys.
  These are roadmap items and are not claimed as built.
- **Not audited. Testnet only. Do not use with real funds.**

## Links

- Repository (open source): `[DIISI SETELAH PUSH: public GitHub URL]`
- Live demo: run locally — see README (`cd frontend && python3 -m http.server 8000`)
- Demo video (±2 min): `[DIISI RATNA: video URL — rekam pakai docs/DEMO-SCRIPT.md]`

## On-chain proof (Stellar Testnet)

- Contract ID: `CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D`
- Explorer: https://stellar.expert/explorer/testnet/contract/CBP5D5HHT4ELOMC3TLGL3LRUCUAN4AHBGCPVD2LHVSE52GOYMKWQQG4D
- Create escrow tx: `ba19e6be4b88ae565ee753600770a73925935638cd6193d7558d3cec44bb1ac9`
- Release tx: `397d7e734eb8cf1561dfdacc5e36a5c5d9c5886700ae3da7546ed1391d70456d`
- Refund tx: `0e04ec4fc4ad8b4a983c554e633c747d7263d0cd8488728fdf2dcd5942c892da`
- Submit delivery tx: `713e15182d35a732a624077afdd2fc8786648f854ab7d9b344af090dea965723` (claim: unit-tested only, not run on-chain — 1-hour review window)

## How to run

```bash
git clone [DIISI SETELAH PUSH: repo URL]
cd agentpay-escrow/frontend
python3 -m http.server 8000
# open http://localhost:8000
```

Contract build/test/deploy instructions: see `contracts/README.md` and root `README.md`.
No environment variables or secrets are required for the demo;
`frontend/config.json` holds only public testnet configuration
(contract ID, RPC URL, explorer URL).

## Tech stack

Stellar Testnet · Soroban (Rust) · SEP-41 / Stellar Asset Contract
token (XLM by default, USDC-ready) · vanilla HTML/CSS/JS frontend ·
SHA-256 task/deliverable commitments.

## Roadmap

Milestone/partial release · optional dispute arbiter · full wallet
integration with USDC/EURC · automatic agent payout for micro-tasks via
x402 · opt-in Blend yield for long-lived escrows · smart-account/passkey
onboarding for non-crypto payers.

---

### Pre-submit checklist (delete before submitting)

- [ ] Official `/rules` page re-read; eligibility & winner verification
      (ID/selfie check, tax form, payee designated) confirmed.
- [ ] Repo public, README has what/who/how-to-run + honest mock section.
- [ ] Contract ID + ≥3 real testnet tx hashes filled in above, in
      README, and in `frontend/config.json`; explorer links clicked.
- [ ] Demo video recorded after deploy, shows real explorer links,
      no secret keys visible.
- [ ] One-command run verified from a clean clone.
- [ ] Submitted by 28 Dec 2026 (deadline 29 Dec 12:00 PST).
