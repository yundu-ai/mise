import { z } from "zod"

import { i18next } from "@/lib/i18n"

export const LocaleSchema = z.enum(["zh-CN", "en-US"])
export type AppLocale = z.infer<typeof LocaleSchema>

export const MoodIdSchema = z.enum(["terracotta", "sage", "charcoal"])
export type MoodId = z.infer<typeof MoodIdSchema>

export const CameraPresetSchema = z.enum(["iso", "top", "front"])
export type CameraPreset = z.infer<typeof CameraPresetSchema>

export const RecipeKeySchema = z.enum(["lionhead", "pumpkin", "vongole", "dongpo", "xiaolongbao"])
export type RecipeKey = z.infer<typeof RecipeKeySchema>

export const WorkbenchRecipeKeySchema = z.enum(["lionhead", "pumpkin", "vongole"])
export type WorkbenchRecipeKey = z.infer<typeof WorkbenchRecipeKeySchema>

export const CollectionKeySchema = z.enum(["slow", "quick", "roast"])
export type CollectionKey = z.infer<typeof CollectionKeySchema>

export const CollectionFilterSchema = z.enum(["all", "slow", "quick", "roast"])
export type CollectionFilter = z.infer<typeof CollectionFilterSchema>

export const DraftStatusSchema = z.enum(["pending", "approved", "rejected"])
export type DraftStatus = z.infer<typeof DraftStatusSchema>

export const LocalizedTextSchema = z.object({
  "zh-CN": z.string().min(1),
  "en-US": z.string().min(1),
})
export type LocalizedText = z.infer<typeof LocalizedTextSchema>

export const ScaledIngredientSchema = z.object({
  id: z.string().min(1),
  name: LocalizedTextSchema,
  amount: z.number().positive(),
  unit: LocalizedTextSchema,
})
export type ScaledIngredient = z.infer<typeof ScaledIngredientSchema>

export const FixedIngredientSchema = z.object({
  id: z.string().min(1),
  name: LocalizedTextSchema,
  note: LocalizedTextSchema,
})
export type FixedIngredient = z.infer<typeof FixedIngredientSchema>

export const CookStepSchema = z.object({
  id: z.string().min(1),
  title: LocalizedTextSchema,
  text: LocalizedTextSchema,
})
export type CookStep = z.infer<typeof CookStepSchema>

export const StarterRecipeSchema = z.object({
  id: z.string().min(1),
  key: RecipeKeySchema,
  name: LocalizedTextSchema,
  collection: CollectionKeySchema,
  baseServings: z.number().int().min(1).max(12),
  cookMinutes: z.number().int().positive(),
  origin: LocalizedTextSchema,
  bundleVersion: z.literal("v2"),
  scaled: z.array(ScaledIngredientSchema).min(1),
  fixed: z.array(FixedIngredientSchema).min(1),
  steps: z.array(CookStepSchema),
})
export type StarterRecipe = z.infer<typeof StarterRecipeSchema>

export const DraftTextSchema = z.union([z.string().min(1), LocalizedTextSchema])
export type DraftText = z.infer<typeof DraftTextSchema>

export const RecipeDraftSchema = z.object({
  id: z.string().min(1),
  title: DraftTextSchema,
  sourceRecipeKey: RecipeKeySchema,
  servings: z.number().int().min(1).max(12),
  proposedDiff: DraftTextSchema,
  originPolicy: DraftTextSchema,
  status: DraftStatusSchema,
  createdAt: z.string().min(1),
})
export type RecipeDraft = z.infer<typeof RecipeDraftSchema>

export const RecipeDraftInputSchema = z.object({
  title: z
    .string()
    .trim()
    .min(2, { error: () => i18next.t("validation.titleMin", { ns: "common" }) })
    .max(80, { error: () => i18next.t("validation.titleMax", { ns: "common" }) }),
  sourceRecipeKey: RecipeKeySchema,
  servings: z
    .number()
    .int()
    .min(1, { error: () => i18next.t("validation.servingsRange", { ns: "common" }) })
    .max(12, { error: () => i18next.t("validation.servingsRange", { ns: "common" }) }),
  proposedDiff: z
    .string()
    .trim()
    .min(8, { error: () => i18next.t("validation.diffMin", { ns: "common" }) })
    .max(280, { error: () => i18next.t("validation.diffMax", { ns: "common" }) }),
  originPolicy: z
    .string()
    .trim()
    .min(4, { error: () => i18next.t("validation.originMin", { ns: "common" }) })
    .max(160, { error: () => i18next.t("validation.originMax", { ns: "common" }) }),
})
export type RecipeDraftInput = z.infer<typeof RecipeDraftInputSchema>

export const StudioSearchSchema = z.object({
  q: z.string().optional().catch(undefined),
  collection: CollectionFilterSchema.optional().catch("all"),
  servings: z.coerce.number().int().min(1).max(12).optional().catch(2),
})
export type StudioSearch = z.infer<typeof StudioSearchSchema>

export function pickText(text: DraftText, locale: AppLocale): string {
  return typeof text === "string" ? text : text[locale]
}
