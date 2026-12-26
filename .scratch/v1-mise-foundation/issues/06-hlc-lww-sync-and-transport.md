# 06: Field-level HLC-LWW incremental sync & mock SyncTransport

**What to build:** Make offline multi-device editing conflict-resilient by maintaining Hybrid Logical Clock (HLC) timestamps and incremental change deltas in SQLite, defining the platform-agnostic `SyncTransport` trait, and implementing deterministic field-level LWW merging, UUID-keyed list-item merging, append-only `CookLog` union, and separated metadata vs. `MediaAsset` binary sync.

**Blocked by:** 02: Dual-state IngredientLine scaling, CookStep & RecipeOrigin Fork; 03: Append-only CookLog timeline attached to Recipe; 04: Content-addressed MediaAsset store & reachability GC

**Status:** ready-for-agent

- [ ] Every mutating operation advances a monotonic HLC timestamp and records an incremental delta suitable for push/pull batching.
- [ ] Merging two diverged devices via an in-memory mock `SyncTransport` preserves concurrent edits to different scalar fields of the same `Recipe` without creating duplicate conflict copies.
- [ ] Concurrent offline edits, insertions, reorders (via fractional indexing), and tombstone deletions on different `IngredientLine` or `CookStep` UUIDs merge independently and deterministically.
- [ ] Concurrent `CookLog` additions from multiple devices merge as an append-only union with zero data loss.
- [ ] Structured metadata deltas sync separately from `MediaAsset` binaries, exposing lazy on-demand asset fetch hooks on `SyncTransport`.
