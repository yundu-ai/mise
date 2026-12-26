# 02: Dual-state IngredientLine scaling, CookStep & RecipeOrigin Fork

**What to build:** Enable users to author realistic Western and Chinese recipes using grouped dual-state `IngredientLine` entries (exact numeric quantities plus flexible non-numeric notes) that scale accurately by target servings without altering stored base values, ordered `CookStep` items with stable UUIDs and optional timer durations, and Copy-on-Write Forking that produces an independent `Recipe` preserving `RecipeOrigin` provenance.

**Blocked by:** 01: Bootstrap Mise workspace & Recipe core round-trip

**Status:** ready-for-agent

- [ ] `IngredientLine` supports optional grouping, standard ingredient name, optional exact numeric quantity and unit, and optional non-numeric note (e.g., "a pinch", "适量", "切丁").
- [ ] Scaling a `Recipe` to a positive target servings multiplies only `IngredientLine` entries with exact numeric quantities, leaves non-numeric notes untouched, rejects zero or negative servings, and does not mutate the canonical stored `Recipe`.
- [ ] `CookStep` items carry immutable stable UUIDs, fractional ordering indices for conflict-free reordering, optional linked `IngredientLine` subset IDs, optional step media IDs, and optional suggested durations.
- [ ] Reordering `IngredientLine` and `CookStep` items persists cleanly through SQLite round-trips.
- [ ] Forking a `Recipe` creates an independent editable copy with its own identity and records `RecipeOrigin` provenance (original, forked with upstream id/author, imported, or AI-generated) so editing the fork never affects the source.
