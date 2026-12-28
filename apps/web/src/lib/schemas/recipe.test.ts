import { describe, expect, it } from "vitest"

import { formatScaledAmount, INITIAL_DRAFTS, STARTER_RECIPES } from "@/lib/data/catalog"

import { pickText, RecipeDraftInputSchema, StudioSearchSchema } from "./recipe"

describe("Mise Zod domain schemas & catalog", () => {
  it("validates StarterPack recipes and initial drafts with stable ids", () => {
    expect(STARTER_RECIPES.length).toBeGreaterThanOrEqual(5)
    expect(INITIAL_DRAFTS).toHaveLength(1)
    for (const recipe of STARTER_RECIPES) {
      expect(pickText(recipe.name, "zh-CN").length).toBeGreaterThan(0)
      expect(pickText(recipe.name, "en-US").length).toBeGreaterThan(0)
      expect(recipe.scaled.length).toBeGreaterThan(0)
      expect(recipe.fixed.length).toBeGreaterThan(0)
    }
  })

  it("formats scaled amounts cleanly without trailing .0", () => {
    expect(formatScaledAmount(300)).toBe("300")
    expect(formatScaledAmount(150.04)).toBe("150")
    expect(formatScaledAmount(45.54)).toBe("45.5")
  })

  it("rejects invalid RecipeDraft inputs and accepts valid proposals", () => {
    const bad = RecipeDraftInputSchema.safeParse({
      title: "a",
      sourceRecipeKey: "lionhead",
      servings: 0,
      proposedDiff: "short",
      originPolicy: "ok",
    })
    expect(bad.success).toBe(false)

    const good = RecipeDraftInputSchema.safeParse({
      title: "清炖狮子头（低钠版）",
      sourceRecipeKey: "lionhead",
      servings: 4,
      proposedDiff: "海盐减半，增加马蹄至 80g 提升清脆口感。",
      originPolicy: "Copy-on-Write 新建分支，原菜谱保持只读。",
    })
    expect(good.success).toBe(true)
  })

  it("recovers safely from invalid studio URL search params", () => {
    const parsed = StudioSearchSchema.parse({
      collection: "nonexistent",
      servings: "999",
    })
    expect(parsed.collection).toBe("all")
    expect(parsed.servings).toBe(2)
  })
})
