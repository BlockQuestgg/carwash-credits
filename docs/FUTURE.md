# Future — V2 Considerations

Not actionable now. Document and revisit when scope expands.

## SPL token purchase support

The `accepted_mints: List<Pubkey>` field exists in state but is unused. When ready:
- Add `PurchaseCreditsWithToken` instruction (new instruction, not a modification)
- Validate mint is in `accepted_mints` list
- Use SPL token transfer CPI via `pinocchio-token`
- Handle ATA creation for treasury

## Global stats account

Add an optional `ProgramStats` PDA (`["stats"]`) tracking:
- Total credits issued / claimed / expired
- Total SOL collected
- Active customer count

Updated by `PurchaseCredits`, `ClaimWash`, `CrankExpireWash`. Useful for dashboards without full account scanning.

## Operator keyring improvements

Current `List<Pubkey>` with `u8` index limits to 255 operators per location. For larger deployments, consider:
- Bitmap-based active/inactive flags
- Separate operator-registry account per location
- `is_active` field per operator key instead of remove-by-index

## Location geolocation (lat/lng coordinates)

Store physical coordinates on `LocationAccount` so clients can render wash locations on a map.

### Account changes

Add two `i64` fields to `LocationAccount`:
- `latitude: i64` — raw bits of an `I16F48` fixed-point value
- `longitude: i64` — raw bits of an `I16F48` fixed-point value

`I16F48` uses 16 integer bits (±180 range covers all coordinates) and 48 fractional bits (~14 decimal places of precision). The fields are `i64` on-chain so the account stays zero-copy / bytemuck-compatible.

### Rust `fixed` crate

Add `fixed = "1.x"` to program and SDK crate dependencies. Conversion:
```rust
use fixed::types::I16F48;

// f64 → on-chain i64
let lat = I16F48::from_num(33.4484_f64);
let raw: i64 = lat.to_bits();

// on-chain i64 → f64
let lat = I16F48::from_bits(raw);
let degrees: f64 = lat.to_num::<f64>();
```

### IDL representation

Fields appear as plain `i64` in the Codama IDL — the fixed-point interpretation lives in the SDK layer, not the IDL. This matches the pattern used by sage-forge's `I8F56` coordinate fields.

### SDK generation updates

`tools/generate-sdks/` would need a post-processing step or hooked module to:
- Re-export `fixed::types::I16F48`
- Provide `lat_from_bits(i64) -> f64` / `lng_from_bits(i64) -> f64` helpers
- Reference: sage-sdk's `hooked/fixed_point/mod.rs` for the pattern

### Client map integration

Add a Leptos component that renders location pins on an interactive map:
- Use a JS map library (e.g., Leaflet) via `wasm-bindgen` interop
- Convert `I16F48` bit representations to `f64` lat/lng before passing to JS
- Display location name, active status, and redemption count in pin popups

### Instruction changes

Either extend `AddLocation` with two new args (`latitude: i64`, `longitude: i64`) or add a separate `UpdateLocationCoords` instruction. A separate instruction avoids breaking existing `AddLocation` callers and lets coordinates be set/updated independently.
