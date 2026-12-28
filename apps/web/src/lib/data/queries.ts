import { QueryClient, queryOptions, useMutation, useQueryClient } from "@tanstack/react-query"

import { INITIAL_DRAFTS, STARTER_RECIPES } from "@/lib/data/catalog"
import {
  type DraftStatus,
  type RecipeDraft,
  type RecipeDraftInput,
  RecipeDraftInputSchema,
  RecipeDraftSchema,
  type StarterRecipe,
  StarterRecipeSchema,
} from "@/lib/schemas/recipe"

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 60_000,
      refetchOnWindowFocus: false,
    },
  },
})

let draftLedger: RecipeDraft[] = [...INITIAL_DRAFTS]

export const recipesQueryOptions = queryOptions({
  queryKey: ["mise", "recipes"] as const,
  queryFn: async (): Promise<StarterRecipe[]> => StarterRecipeSchema.array().parse(STARTER_RECIPES),
  initialData: () => [...STARTER_RECIPES],
})

export const draftsQueryOptions = queryOptions({
  queryKey: ["mise", "drafts"] as const,
  queryFn: async (): Promise<RecipeDraft[]> => RecipeDraftSchema.array().parse(draftLedger),
  initialData: () => [...draftLedger],
})

export function useCreateDraftMutation() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: async (input: RecipeDraftInput): Promise<RecipeDraft> => {
      const validated = RecipeDraftInputSchema.parse(input)
      const now = new Date()
      const stamp = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(
        now.getDate(),
      ).padStart(2, "0")} ${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`
      const created = RecipeDraftSchema.parse({
        id: `draft-${Date.now()}`,
        title: validated.title,
        sourceRecipeKey: validated.sourceRecipeKey,
        servings: validated.servings,
        proposedDiff: validated.proposedDiff,
        originPolicy: validated.originPolicy,
        status: "pending",
        createdAt: stamp,
      })
      draftLedger = [created, ...draftLedger]
      return created
    },
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: draftsQueryOptions.queryKey })
    },
  })
}

export function useReviewDraftMutation() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: async ({ id, status }: { id: string; status: DraftStatus }): Promise<RecipeDraft> => {
      let updated: RecipeDraft | undefined
      draftLedger = draftLedger.map((draft) => {
        if (draft.id !== id) return draft
        updated = RecipeDraftSchema.parse({ ...draft, status })
        return updated
      })
      if (!updated) {
        throw new Error(`Draft not found: ${id}`)
      }
      return updated
    },
    onSuccess: async () => {
      await qc.invalidateQueries({ queryKey: draftsQueryOptions.queryKey })
    },
  })
}
