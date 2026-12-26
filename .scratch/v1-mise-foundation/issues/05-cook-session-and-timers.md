# 05: Multi-session CookSession & concurrent CookingTimer engine

**What to build:** Support immersive, multi-dish cooking by allowing multiple active `CookSession` instances simultaneously—each tracking target servings, ingredient check-offs, and step completion independently—paired with a concurrent `CookingTimer` state machine exposed as a persistent global timer tray in the semantic tree.

**Blocked by:** 02: Dual-state IngredientLine scaling, CookStep & RecipeOrigin Fork

**Status:** ready-for-agent

- [ ] Users can start, switch between, and finish multiple concurrent `CookSession` instances for different (or repeated) `Recipe`s without losing progress or checked-off items.
- [ ] Each `CookSession` computes scaled `IngredientLine` quantities from its chosen target servings without altering the underlying `Recipe`.
- [ ] Users can launch a `CookingTimer` with one tap from any `CookStep` with a suggested duration or create a manual `CookingTimer`.
- [ ] Each `CookingTimer` supports start, pause, resume, add/subtract time, reset, cancel, and deterministic expiration transitions (tested with a controllable clock).
- [ ] The `KernelApp` semantic tree exposes a unified global active timer summary spanning all active `CookSession`s whenever timers exist.
