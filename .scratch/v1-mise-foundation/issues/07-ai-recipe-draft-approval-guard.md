# 07: Approval-gated AI RecipeDraft guard & MCP-ready actions

**What to build:** Enforce Mise's AI safety boundary inside the headless `KernelApp` so any AI/Agent-initiated `Recipe` creation or modification must stage a `RecipeDraft` and pass through Ironside `Approval` before touching the live cookbook, while exposing clean accept/discard and diff-friendly draft queries for future built-in AI (`AiProvider`) and external MCP clients.

**Blocked by:** 02: Dual-state IngredientLine scaling, CookStep & RecipeOrigin Fork

**Status:** ready-for-agent

- [ ] Direct create/update/delete `Action`s on live `Recipe` records initiated by an AI/Agent actor without approval are rejected by the `KernelApp`.
- [ ] An AI/Agent actor can propose a new or modified `Recipe` by creating a `RecipeDraft`, leaving the live cookbook unchanged until reviewed.
- [ ] Users can inspect pending `RecipeDraft`s (including the target `Recipe` when modifying an existing one), accept them (committing the change with appropriate `RecipeOrigin` provenance), or discard them cleanly.
- [ ] Draft review, accept, and discard actions emit structured `Action` transitions compatible with Ironside's `Approval` and MCP action contracts.
