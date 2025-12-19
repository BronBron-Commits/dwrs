# dwrs (Active Worlds Rust SDK Research)

`dwrs` is a Rust-based research harness for reverse-engineering the
Active Worlds Classic SDK (`ClassicSdk.dll`).

This project is **not** a client and **not** a reimplementation.
It is a controlled, incremental experiment log used to discover
the correct SDK lifecycle, predicates, and configuration requirements.

## Current Status (Log 006)

The following lifecycle has been confirmed:

- `aw_init(version >= 58)` ✔ (version-gated initialization)
- `aw_create(NULL, 6671)` ✔ (instance creation)
- `aw_string_set(...)` ✔ (dynamic symbol resolution)
- `aw_enter()` → returns `rc = 31` (clean failure, no crash)

At this point:
- All bootstrap and ABI issues are resolved
- The SDK enforces semantic predicates instead of crashing
- Remaining work is configuration/credential discovery

## Methodology

- One predicate per experiment
- No speculative state machines
- No retries or fallback logic
- Crashes are treated as signals, not errors
- Every meaningful behavior change is logged and committed

## Legal / Licensing

This repository does **not** distribute the Active Worlds SDK or any
third-party binaries. You must supply your own SDK files locally.

## Next Steps

- Identify and satisfy remaining string predicates (e.g. password)
- Advance `aw_enter` past `rc = 31`
- Introduce callbacks only after stable entry

