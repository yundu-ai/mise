# 04: Content-addressed MediaAsset store & reachability GC

**What to build:** Store recipe cover images, step photos, and `CookLog` photos outside SQLite as immutable content-addressed `MediaAsset` blobs keyed by lowercase hex SHA-256 (`MediaId`), with automatic image size normalization metadata (long edge ≤ 2048px), cross-entity deduplication, and safe reachability-based garbage collection.

**Blocked by:** 01: Bootstrap Mise workspace & Recipe core round-trip

**Status:** ready-for-agent

- [ ] Storing binary image data computes its SHA-256 `MediaId`, writes the file to the local media directory outside SQLite, and stores only metadata (dimensions, format, optional placeholder) in SQLite.
- [ ] Storing identical image bytes across multiple `Recipe`s, `CookStep`s, or `CookLog`s deduplicates to a single physical file on disk.
- [ ] Input image normalization enforces the long-edge `<= 2048px` policy (or cleanly reports unsupported/corrupt inputs without corrupting the store).
- [ ] Reachability GC identifies and removes only unreferenced `MediaId` files and never deletes any `MediaAsset` still referenced by a live `Recipe`, `CookStep`, or `CookLog`.
