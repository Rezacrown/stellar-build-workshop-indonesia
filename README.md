# AttendChain

A simple Soroban smart contract for event/workshop attendance tracking on the Stellar blockchain.

## Overview

This contract allows event organizers to track attendance directly on-chain. Each participant can sign in once, and the record remains permanently stored on the Stellar network.

## Features

- **Single Sign-in** - Each wallet address can only attend once (no duplicates)
- **Immutable Records** - Attendance data is permanently stored on blockchain
- **View Functions** - Query attendees list and count without modifying state
- **Authentication** - Requires wallet signature to prevent unauthorized check-ins

## Contract Functions

### `attend_event(caller: Address) -> String`

Allows a participant to check-in to the event. Requires authentication from the caller's wallet.

**Returns:** `"Attendance recorded"` on success or `"Already attended"` if duplicate

### `get_attendees() -> Vec<Address>`

Returns a list of all wallet addresses that have attended the event.

### `get_attendee_count() -> u32`

Returns the total number of attendees.

## Data Storage

- `attendees` - Vector storing all unique attendee addresses

## Deployment

### Testnet

**Contract Address:**

```
CCJ3ZMSABGTFHV3BPZJZAVOBB2DRAI4CGOGCXRHBKQGC4DHEHQRK7ESV
```

**Transaction Links:**

- WASM Upload: https://stellar.expert/explorer/testnet/tx/7b65292df8c08f50b2960a3e2883893834665bb192d3986b448a90666dd1e114
- Contract Deploy: https://stellar.expert/explorer/testnet/tx/36292adc079da14a54c631ef022cc4f49a73e134bda711f01eeec0f572caf043

**Explorer:** https://lab.stellar.org/r/testnet/contract/CCJ3ZMSABGTFHV3BPZJZAVOBB2DRAI4CGOGCXRHBKQGC4DHEHQRK7ESV

## Usage Example

```rust
// Attend event
client.attend_event(&user_address);

// Get all attendees
let attendees = client.get_attendees();

// Get attendee count
let count = client.get_attendee_count();
```

## Testing

```bash
cargo test --manifest-path contracts/POAC/Cargo.toml
```

## Tech Stack

- Soroban SDK
- Rust
- Stellar Blockchain

## Screenshots

![AttendChain Dashboard](./img/ss-my-app.jpeg)

## License

MIT
