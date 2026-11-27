# System Requirements Specification: The Good Deed Gamble

## 1. System Overview
**The Good Deed Gamble** is a decentralized Learn-to-Earn escrow protocol on Solana that connects sponsors with under-resourced youth learners. Sponsors lock funds into transparent on-chain bounty pools, whitelisted community verifiers gate access to prevent Sybil attacks, and learners receive instant micro-payouts plus verifiable on-chain skill credentials upon completing practical upskilling milestones.

---

## 2. Functional Requirements

### 2.1 Sponsor / Business Actor
* **FR-1.1 Create Bounty Pool (`create_pool`):** A sponsor can initialize a `BountyPool` Program Derived Address (PDA), deposit initial funds (`SOL` for Devnet MVP; `USDC` SPL token architecture for mainnet), set the fixed `reward_per_quest`, set a `daily_verifier_cap`, and designate one trusted `verifier` wallet public key.
* **FR-1.2 Fund Top-Up (`fund_pool`):** A sponsor can deposit additional funds into an existing `BountyPool` PDA at any time.
* **FR-1.3 Talent Pipeline Discovery (`view_talent_pipeline`):** A sponsor can view a ranked leaderboard of `LearnerPass` accounts tied to their pool, identifying learners who have completed 100% of the track to unlock recruitment contact details.

### 2.2 Whitelisted Community Verifier Actor
* **FR-2.1 Issue Non-Transferable Learner Pass (`issue_learner_pass`):** Only the `verifier` registered on a `BountyPool` can initialize a `LearnerPass` PDA for a verified youth learner's wallet, gating pool access against automated Sybil bots.
* **FR-2.2 Co-Sign Milestone Verification (`claim_milestone`):** The verifier reviews off-chain proof of upskilling (e.g., GitHub repository link or practical assessment) and co-signs the on-chain claim transaction to authorize fund release.

### 2.3 Youth Learner Actor
* **FR-3.1 View Quest Track & Eligibility:** A learner can connect their wallet to check if they hold an active `LearnerPass` PDA and view available quests alongside their completion status.
* **FR-3.2 Submit Proof & Claim Micro-Payout (`claim_milestone`):** Once verified, the learner receives an instant transfer of `reward_per_quest` directly from the `BountyPool` PDA to their personal wallet, and their on-chain `completed_quests_bitmap` and `reputation_score` update atomically.
* **FR-3.3 Off-Ramp Bridge Preview:** A learner can view their earned balance in local currency equivalent and trigger the mobile money / retail voucher bridge workflow.

---

## 3. Non-Functional Requirements

### 3.1 Security & Anti-Abuse
* **NFR-1.1 Sybil Resistance:** Unverified wallets cannot invoke `claim_milestone`; the Anchor program enforces strict PDA seed derivation (`["pass", pool_pubkey, learner_pubkey]`).
* **NFR-1.2 Double-Claim Prevention:** Each quest index (`0` to `15`) is tracked via a `u16` bitmask (`completed_quests_bitmap`). Attempting to claim a bit already set to `1` must revert with `QuestAlreadyClaimed`.
* **NFR-1.3 Collusion & Drain Mitigation:** The smart contract enforces a rolling 24-hour `daily_verifier_cap` (`spent_today <= daily_verifier_cap`) so a compromised or colluding verifier cannot drain an entire pool in a single window.
* **NFR-1.4 Trustless Custody:** Escrowed funds reside strictly inside the `BountyPool` PDA controlled by program logic—neither the platform UI nor the verifier can withdraw funds to arbitrary addresses.

### 3.2 Performance & Cost
* **NFR-2.1 Settlement Latency:** Milestone payouts must settle on Solana Devnet in under `2 seconds` (standard ~400ms block finality).
* **NFR-2.2 Fee Efficiency:** On-chain transaction fees must remain below `$0.001` equivalent so micro-grants ($2–$5) retain >99.9% of their value.

---

## 4. Explicit Scope Boundaries (48-Hour Hackathon MVP)

| Component | Included in Live Devnet MVP | Documented as Architectural Hook (Post-Hackathon) |
| :--- | :--- | :--- |
| **Escrow & Payouts** | Rust Anchor program (`create_pool`, `issue_learner_pass`, `claim_milestone`) on Solana Devnet using test SOL. | SPL `USDC` / `ZARsc` stablecoin vault support. |
| **Sybil Gating** | On-chain `LearnerPass` PDA issued by sponsor-whitelisted verifier. | Civic Pass / World ID integration for permissionless public pools. |
| **Verification** | Manual verifier co-signature in the Verifier UI tab. | Automated GitHub webhook oracle verifying commits/PRs via Ed25519 signatures. |
| **Fiat Off-Ramp** | Simulated "Redeem to Airtime / Grocery Voucher" flow showing ZAR conversion. | Live Kotani Pay / Yellow Card mobile money API integration. |
