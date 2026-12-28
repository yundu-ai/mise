import { resources } from "@/lib/i18n"
import {
  type CollectionKey,
  type LocalizedText,
  type RecipeDraft,
  RecipeDraftSchema,
  type RecipeKey,
  type StarterRecipe,
  StarterRecipeSchema,
} from "@/lib/schemas/recipe"

interface StructuralRecipe {
  id: string
  key: RecipeKey
  collection: CollectionKey
  baseServings: number
  cookMinutes: number
  scaled: ReadonlyArray<{ id: string; amount: number }>
  fixed: readonly string[]
  steps: readonly string[]
}

const STRUCTURAL_RECIPES: readonly StructuralRecipe[] = [
  {
    id: "rcp-lionhead",
    key: "lionhead",
    collection: "slow",
    baseServings: 2,
    cookMinutes: 75,
    scaled: [
      { id: "lionhead-pork", amount: 300 },
      { id: "lionhead-chestnut", amount: 60 },
      { id: "lionhead-stock", amount: 450 },
      { id: "lionhead-cabbage", amount: 160 },
      { id: "lionhead-eggwhite", amount: 1 },
    ],
    fixed: ["lionhead-scallion-water", "lionhead-salt", "lionhead-pepper", "lionhead-ginger"],
    steps: ["step-dice", "step-fold", "step-poach", "step-simmer"],
  },
  {
    id: "rcp-pumpkin",
    key: "pumpkin",
    collection: "roast",
    baseServings: 2,
    cookMinutes: 35,
    scaled: [
      { id: "pumpkin-squash", amount: 420 },
      { id: "pumpkin-miso", amount: 24 },
      { id: "pumpkin-butter", amount: 18 },
      { id: "pumpkin-mirin", amount: 15 },
    ],
    fixed: ["pumpkin-sesame", "pumpkin-pepper", "pumpkin-thyme"],
    steps: [],
  },
  {
    id: "rcp-vongole",
    key: "vongole",
    collection: "quick",
    baseServings: 2,
    cookMinutes: 20,
    scaled: [
      { id: "vongole-clams", amount: 450 },
      { id: "vongole-pasta", amount: 180 },
      { id: "vongole-wine", amount: 80 },
      { id: "vongole-oil", amount: 30 },
    ],
    fixed: ["vongole-garlic", "vongole-parsley", "vongole-chili", "vongole-water"],
    steps: [],
  },
  {
    id: "rcp-dongpo",
    key: "dongpo",
    collection: "slow",
    baseServings: 4,
    cookMinutes: 120,
    scaled: [
      { id: "dongpo-pork", amount: 700 },
      { id: "dongpo-wine", amount: 240 },
      { id: "dongpo-sugar", amount: 45 },
      { id: "dongpo-soy", amount: 60 },
    ],
    fixed: ["dongpo-scallion", "dongpo-ginger"],
    steps: [],
  },
  {
    id: "rcp-xiaolongbao",
    key: "xiaolongbao",
    collection: "quick",
    baseServings: 2,
    cookMinutes: 45,
    scaled: [
      { id: "xlb-pork", amount: 220 },
      { id: "xlb-crab", amount: 90 },
      { id: "xlb-aspic", amount: 140 },
      { id: "xlb-flour", amount: 150 },
    ],
    fixed: ["xlb-vinegar"],
    steps: [],
  },
]

interface RecipeLocaleEntry {
  name: string
  origin: string
  scaled: Record<string, { name: string; unit: string }>
  fixed: Record<string, { name: string; note: string }>
  steps: Record<string, { title: string; text: string }>
}

function localizedPair(zh: string, en: string): LocalizedText {
  return { "zh-CN": zh, "en-US": en }
}

function buildStarterRecipes(): StarterRecipe[] {
  const zhRecipes = resources["zh-CN"].recipes.recipes as Record<RecipeKey, RecipeLocaleEntry>
  const enRecipes = resources["en-US"].recipes.recipes as Record<RecipeKey, RecipeLocaleEntry>

  return STRUCTURAL_RECIPES.map((item) => {
    const zh = zhRecipes[item.key]
    const en = enRecipes[item.key]
    return {
      id: item.id,
      key: item.key,
      name: localizedPair(zh.name, en.name),
      collection: item.collection,
      baseServings: item.baseServings,
      cookMinutes: item.cookMinutes,
      origin: localizedPair(zh.origin, en.origin),
      bundleVersion: "v2",
      scaled: item.scaled.map((s) => ({
        id: s.id,
        amount: s.amount,
        name: localizedPair(zh.scaled[s.id]?.name ?? s.id, en.scaled[s.id]?.name ?? s.id),
        unit: localizedPair(zh.scaled[s.id]?.unit ?? "g", en.scaled[s.id]?.unit ?? "g"),
      })),
      fixed: item.fixed.map((fId) => ({
        id: fId,
        name: localizedPair(zh.fixed[fId]?.name ?? fId, en.fixed[fId]?.name ?? fId),
        note: localizedPair(zh.fixed[fId]?.note ?? "", en.fixed[fId]?.note ?? ""),
      })),
      steps: item.steps.map((stepId) => ({
        id: stepId,
        title: localizedPair(zh.steps[stepId]?.title ?? stepId, en.steps[stepId]?.title ?? stepId),
        text: localizedPair(zh.steps[stepId]?.text ?? "", en.steps[stepId]?.text ?? ""),
      })),
    }
  })
}

export const STARTER_RECIPES: readonly StarterRecipe[] = StarterRecipeSchema.array().parse(buildStarterRecipes())

export const INITIAL_DRAFTS: readonly RecipeDraft[] = RecipeDraftSchema.array().parse([
  {
    id: "draft-pumpkin-low-sugar",
    title: localizedPair(resources["zh-CN"].recipes.defaultDraft.title, resources["en-US"].recipes.defaultDraft.title),
    sourceRecipeKey: "pumpkin",
    servings: 2,
    proposedDiff: localizedPair(
      resources["zh-CN"].recipes.defaultDraft.proposedDiff,
      resources["en-US"].recipes.defaultDraft.proposedDiff,
    ),
    originPolicy: localizedPair(
      resources["zh-CN"].recipes.defaultDraft.originPolicy,
      resources["en-US"].recipes.defaultDraft.originPolicy,
    ),
    status: "pending",
    createdAt: "2026-12-27 14:20",
  },
])

export function formatScaledAmount(value: number): string {
  const rounded = Math.round(value * 10) / 10
  return Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1)
}
