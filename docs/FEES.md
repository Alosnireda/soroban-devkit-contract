# Approximate contract call fees

These are **testnet simulation minimum resource fees**, in stroops (1 XLM =
10,000,000 stroops), captured on 2026-12-18 with `stellar contract invoke
--send no --cost --very-verbose`. They are snapshots of one invocation per
contract, not stable prices or a benchmark of every method. Network protocol
settings, storage state, TTL renewal, arguments, and the selected method can
change the result substantially. They also exclude any inclusion fee added by
the network.

| Contract | Simulated call | Minimum resource fee (stroops) | Approx. XLM |
| --- | --- | ---: | ---: |
| `token` | `decimals()` | 6,313 | 0.0006313 |
| `access-control` | `role_admin("test")` | 63,837,581 | 6.3837581 |
| `upgradeable` | `version()` | 56,619,755 | 5.6619755 |
| `multisig` | `threshold()` | 111,314,134 | 11.1314134 |
| `event-rich` | `emit_primitive_types()` | 7,702 | 0.0007702 |
| `oracle` | `admin()` | 73,782,557 | 7.3782557 |

In these specific simulations, the view methods that renewed persistent
instance storage (`access-control`, `upgradeable`, `multisig`, and `oracle`)
were much more expensive than the stateless-shaped token and event fixture
calls. Treat that as a storage/TTL effect in these sampled calls, not a
general ranking of all operations in each contract.

The deployed `escrow` and `vesting` instances did not have a readable record
at ID `0`; their attempted lookups failed and are not cost measurements. The
deployed `dao-voting` instance had no initialized proposal at ID `0`, so that
lookup also failed. No number is inferred for those contracts. To reproduce
or update the samples, use a valid record ID for stateful lookups and record
the `min_resource_fee` shown by `--very-verbose` output.
