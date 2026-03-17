# Errors

The program defines a custom error enum in `program/src/error.rs`. These errors are returned when instruction validation or execution fails.

## Error Variants

| Error | Message | When It Occurs |
|-------|---------|----------------|
| `OperationsPaused` | Operations are paused | `state.cease_ops != 0` on any cease_ops-checked instruction |
| `Unauthorized` | Unauthorized access | Signer doesn't match expected authority (admin, customer, or operator) |
| `InvalidKeyIndex` | Invalid operator key index | `key_index` argument doesn't map to a valid entry in `operator.ops_keys` |
| `InsufficientCredits` | Insufficient credits in vault | `vault.balance` is less than the requested credit amount |
| `LocationInactive` | Location is inactive | `location.is_active == 0` during a wash redemption |
| `ReceiptNotPending` | Receipt is not in pending status | Attempting to claim or expire a receipt that isn't in pending state |
| `ReceiptNotExpired` | Receipt has not expired | Calling `CrankExpireWash` before `receipt.expires_at` has passed |
| `Overflow` | Arithmetic overflow | Multiplication or addition would exceed `u64::MAX` |
| `InvalidQuantity` | Invalid quantity | Purchase quantity is zero |

## cease_ops Behavior

The `cease_ops` flag on `CarWashState` acts as a global kill switch. When set to `1`:

- **Checked:** `AddLocation`, `CreateOperator`, `AddOpsKey`, `RemoveOpsKey`, `CreateCustomer`, `PurchaseCredits`, `RedeemWash`, `ClaimWash`
- **Not checked:** `InitializeState` (creating it), `UpdateState` (admin must be able to un-pause), `CrankExpireWash` (protective — returns customer funds)
