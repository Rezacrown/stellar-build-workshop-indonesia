# AttendChain - Project Plan

## Overview
Smart contract untuk attendance tracking event/workshop. Peserta check-in dan mendapatkan certificate token yang immutable di blockchain.

## Contract Functions

### 1. `attend_event(address: Address)`
- Caller check-in ke event
- Simpan address ke list attendees
- Emit event attendance
- Return success/failure

### 2. `get_attendees() -> Vec<Address>`
- Return semua address yang sudah attend
- View function (tidak modify state)

### 3. `get_attendee_count() -> u32`
- Return jumlah total attendees
- View function

## Data Storage
- `attendees: Vec<Address>` - List of all attendee addresses
- `has_attended: Map<Address, bool>` - Check if address already attended

## Constraints
- 1 address hanya bisa attend 1x (no duplicate)
- Hanya contract deployer yang bisa reset event

## Future Enhancements (Optional)
- Tambah event name/date
- Certificate NFT minting
- Event verification dengan signature
