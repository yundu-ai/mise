# 08: Portable RecipeBundle (.mise) & Markdown import/export

**What to build:** Give users portable, server-free backup and sharing by supporting self-contained `.mise` `RecipeBundle` archives (UTI `com.mise.recipe-bundle`, ZIP containing versioned JSON manifest plus deduplicated `MediaAsset`s) and human-readable Markdown bidirectional import/export.

**Blocked by:** 02: Dual-state IngredientLine scaling, CookStep & RecipeOrigin Fork; 03: Append-only CookLog timeline attached to Recipe; 04: Content-addressed MediaAsset store & reachability GC

**Status:** ready-for-agent

- [ ] Exporting one or more `Recipe`s (optionally with `CookLog`s) produces a valid `.mise` ZIP `RecipeBundle` containing a versioned JSON manifest and every referenced `MediaAsset`.
- [ ] Importing a `.mise` `RecipeBundle` creates independent owned `Recipe` copies with `RecipeOrigin` metadata recorded and deduplicates `MediaAsset`s by SHA-256.
- [ ] Import validation rejects malformed manifests, unsupported schema versions, and unsafe archive entries (such as path traversal attempts) without mutating the local database or media store.
- [ ] Markdown export produces readable recipe text preserving grouped dual-state `IngredientLine` entries and optional `CookStep` durations, and Markdown import round-trips them cleanly.
