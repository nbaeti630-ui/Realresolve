# RealResolve — Self-Resolving Prediction Market

A prediction market for real-world events (starting with the **2026 FIFA World Cup**)
that **resolves itself** — no oracle, no keeper bot, no indexer.

Users bet YES/NO on an outcome, funds are escrowed, and when the deadline hits the
program fetches the **real result from the internet** and pays the winners automatically.

## Why Rialo?

On most chains, a prediction market needs a stack of middleware:

| Need | Typical chain | Rialo (native) |
| --- | --- | --- |
| Know the real-world result | Oracle (e.g. Chainlink) | **Edge** — call a Web2 API directly from the program |
| Trigger payout on time | Keeper / bot | **Execution Engine** — event-driven conditional tx |
| Easy UX, no gas | Wallet + gas token | **Cruise** — gasless transactions |

> One program, zero middleware. That is the thesis this project demonstrates.

## Status

A **working local prototype in Rust** that already:

- Models escrow, YES/NO betting, and proportional payouts
- Runs **many markets at once**
- Fetches **real match scores** from a public sports API (TheSportsDB)
- **Auto-resolves** each market from the real score

Next step: port the on-chain pieces to the **Rialo CDK** on devnet (see Roadmap).

## Run it

Requires Rust (https://rustup.rs).

git clone https://github.com/nbaeti630-ui/realresolve.git
cd realresorve
cargo run

## Roadmap

- [x] Local prototype: escrow + betting + proportional payout
- [x] Multi-market support
- [x] Fetch real result from a Web2 API and auto-resolve
- [ ] Port to Rialo CDK (wallet, sign, send to devnet)
- [ ] On-chain program: create_market / place_bet
- [ ] Event-driven resolve via Execution Engine + Edge
- [ ] Gasless betting via Cruise + simple web UI

## Fun fact

Built and tested entirely on an Android phone using Termux.

## Links

- Rialo: https://rialo.io
- Say hi: https://x.com/RialoHQ
