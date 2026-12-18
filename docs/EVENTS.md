# event-rich events

`event-rich` is a test fixture. Each event is emitted by the method listed
below; topics and data are the Soroban values passed to `Events::publish` in
`contracts/event-rich/src/lib.rs`. Unless noted otherwise, each event has one
topic (the event name) and the listed data value.

| Method | Event name | Topics | Data |
| --- | --- | --- | --- |
| `emit_primitive_types` | `u32_event` | `("u32_event",)` | `u32` = `42` |
| `emit_primitive_types` | `i32_event` | `("i32_event",)` | `i32` = `-42` |
| `emit_primitive_types` | `u64_event` | `("u64_event",)` | `u64` = `1_000_000` |
| `emit_primitive_types` | `i64_event` | `("i64_event",)` | `i64` = `-1_000_000` |
| `emit_primitive_types` | `bool_true` | `("bool_true",)` | `bool` = `true` |
| `emit_primitive_types` | `bool_false` | `("bool_false",)` | `bool` = `false` |
| `emit_big_numbers` | `u128_event` | `("u128_event",)` | `u128::MAX` |
| `emit_big_numbers` | `i128_event` | `("i128_event",)` | `i128::MIN` |
| `emit_strings` | `symbol_event` | `("symbol_event",)` | `Symbol` = `hello` |
| `emit_strings` | `string_event` | `("string_event",)` | `String` = `hello from soroban` |
| `emit_strings` | `bytes_event` | `("bytes_event",)` | `Bytes` = `DEADBEEF` |
| `emit_collections` | `vec_event` | `("vec_event",)` | `Vec<u32>` = `[1, 2, 3]` |
| `emit_collections` | `map_event` | `("map_event",)` | `Map<Symbol, i128>` = `{amount: 1_000_000, fee: 100}` |
| `emit_address` | `address_event` | `("address_event", address)` | The same `Address` supplied to the method |
| `emit_muxed_address` | `muxed_address_event` | `("muxed_address_event",)` | The supplied `MuxedAddress` |
| `emit_wider_numbers` | `u256_event` | `("u256_event",)` | `U256` = `u32::MAX + 1` |
| `emit_wider_numbers` | `i256_event` | `("i256_event",)` | `I256` = `i32::MIN - 1` |
| `emit_time_types` | `timepoint_event` | `("timepoint_event",)` | `Timepoint` = Unix time `1_700_000_000` |
| `emit_time_types` | `duration_event` | `("duration_event",)` | `Duration` = `3_600` seconds |
| `emit_error` | `error_event` | `("error_event",)` | Contract `Error` code `6` |

These are the contract's explicit published events. Soroban may also return
diagnostic events for failed invocations; those are runtime diagnostics, not
events published by this contract.
