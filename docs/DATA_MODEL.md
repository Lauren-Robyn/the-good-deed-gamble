# On-Chain Data Model & State Specification

## 1. PDA Seed Derivations
* **`BountyPool` PDA:** `seeds = [b"pool", sponsor.key().as_ref(), &pool_id.to_le_bytes()]`
* **`LearnerPass` PDA:** `seeds = [b"pass", pool.key().as_ref(), learner.key().as_ref()]`

---

## 2. Account Byte Schemas

### 2.1 `BountyPool` (`8 + 113 = 121 bytes`)
Holds escrowed SOL directly in its native PDA lamport balance (minus rent-exempt minimum).

| Field | Type | Bytes | Description |
| :--- | :--- | :--- | :--- |
| `discriminator` | `[u8; 8]` | 8 | Anchor account type discriminator |
| `sponsor` | `Pubkey` | 32 | Creator & funder of the pool |
| `verifier` | `Pubkey` | 32 | Whitelisted verifier authorized to issue passes & co-sign claims |
| `pool_id` | `u64` | 8 | Unique pool sequence number for this sponsor |
| `reward_per_quest` | `u64` | 8 | Lamports transferred per verified quest |
| `daily_verifier_cap` | `u64` | 8 | Maximum lamports releasable per 24-hour window |
| `spent_today` | `u64` | 8 | Cumulative lamports paid out in the current 24h window |
| `last_reset_unix` | `i64` | 8 | Unix timestamp when the 24h window started |
| `bump` | `u8` | 1 | PDA canonical bump |

### 2.2 `LearnerPass` (`8 + 79 = 87 bytes`)
Non-transferable credential PDA gating pool access and recording verifiable progress.

| Field | Type | Bytes | Description |
| :--- | :--- | :--- | :--- |
| `discriminator` | `[u8; 8]` | 8 | Anchor account type discriminator |
| `learner` | `Pubkey` | 32 | Youth learner wallet address |
| `pool` | `Pubkey` | 32 | Associated `BountyPool` PDA |
| `completed_quests_bitmap` | `u16` | 2 | Bitmask tracking quests `0..15` (`1 << quest_id`) |
| `total_earned` | `u64` | 8 | Total lamports earned from this pool |
| `reputation_score` | `u32` | 4 | Cumulative skill score (`25` points per quest) |
| `bump` | `u8` | 1 | PDA canonical bump |

---

## 3. State Transition Rules (Bitmask)
* **Initial State:** `completed_quests_bitmap = 0b0000` (`0`)
* **Quest Claim Check:** `(completed_quests_bitmap & (1 << quest_id)) == 0`
* **State Update:** `completed_quests_bitmap |= (1 << quest_id)`
* **Track Completion (4 Quests):** `completed_quests_bitmap == 0b1111` (`15`) -> Eligible for Sponsor Talent Pipeline unlock.
