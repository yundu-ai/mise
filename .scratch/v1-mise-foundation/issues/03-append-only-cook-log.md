# 03: Append-only CookLog timeline attached to Recipe

**What to build:** Let users capture each real-world cooking attempt as an independent `CookLog` attached to a `Recipe`—recording date, taste rating, adjustment notes, and optional media references—so they can review a chronological cooking timeline without polluting or mutating the canonical `Recipe`.

**Blocked by:** 01: Bootstrap Mise workspace & Recipe core round-trip

**Status:** ready-for-agent

- [ ] Users can add, list chronologically, and delete `CookLog` entries associated with a `Recipe` via typed `KernelApp` actions.
- [ ] Creating, updating notes on, or deleting a `CookLog` never modifies the parent `Recipe`'s fields or timestamp.
- [ ] `CookLog` entries persist cleanly in SQLite and support optional `MediaAsset` ID references for finished-dish photos.
- [ ] Removing a `Recipe` handles its attached `CookLog` entries consistently without leaving dangling foreign references.
