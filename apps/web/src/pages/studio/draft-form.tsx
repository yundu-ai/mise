import { PaperPlaneTiltIcon } from "@phosphor-icons/react"
import { useForm } from "@tanstack/react-form"
import { useQuery } from "@tanstack/react-query"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Textarea } from "@/components/ui/textarea"
import { toast } from "@/components/ui/toast"
import { recipesQueryOptions, useCreateDraftMutation } from "@/lib/data/queries"
import { pickText, type RecipeDraftInput, RecipeDraftInputSchema, type RecipeKey } from "@/lib/schemas/recipe"
import { preferencesSelectors, usePreferencesStore } from "@/stores/preferences"

interface DraftProposalFormProps {
  onSuccess?: () => void
  onCancel?: () => void
}

function normalizeErrors(errors: unknown[]): Array<{ message?: string } | undefined> {
  return errors.map((err) => {
    if (typeof err === "string") return { message: err }
    if (err && typeof err === "object" && "message" in err && typeof err.message === "string") {
      return { message: err.message }
    }
    return undefined
  })
}

export function DraftProposalForm({ onSuccess, onCancel }: DraftProposalFormProps) {
  const { t } = useTranslation("common")
  const locale = usePreferencesStore(preferencesSelectors.locale)
  const { data: recipes = [] } = useQuery(recipesQueryOptions)
  const createDraft = useCreateDraftMutation()

  const recipeItems = recipes.map((recipe) => ({
    label: pickText(recipe.name, locale),
    value: recipe.key as RecipeKey,
  }))

  const defaultValues: RecipeDraftInput = {
    title: "",
    sourceRecipeKey: "lionhead",
    servings: 2,
    proposedDiff: "",
    originPolicy: t("draft.fieldOriginPlaceholder"),
  }

  const form = useForm({
    defaultValues,
    validators: {
      onSubmit: RecipeDraftInputSchema,
    },
    onSubmit: async ({ value }) => {
      const created = await createDraft.mutateAsync(value)
      toast.add({
        title: t("draft.toastCreatedTitle"),
        description: t("draft.toastCreatedDesc", { title: pickText(created.title, locale) }),
        type: "success",
      })
      form.reset()
      onSuccess?.()
    },
  })

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault()
        e.stopPropagation()
        void form.handleSubmit()
      }}
      noValidate
    >
      <FieldGroup className="gap-4">
        <form.Field name="title">
          {(field) => {
            const invalid = field.state.meta.isTouched && field.state.meta.errors.length > 0
            return (
              <Field data-invalid={invalid || undefined}>
                <FieldLabel htmlFor="draft-title">{t("draft.fieldTitle")}</FieldLabel>
                <Input
                  id="draft-title"
                  value={field.state.value}
                  onBlur={field.handleBlur}
                  onChange={(e) => field.handleChange(e.target.value)}
                  placeholder={t("draft.fieldTitlePlaceholder")}
                  aria-invalid={invalid || undefined}
                />
                {invalid && <FieldError errors={normalizeErrors(field.state.meta.errors)} />}
              </Field>
            )
          }}
        </form.Field>

        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <form.Field name="sourceRecipeKey">
            {(field) => (
              <Field>
                <FieldLabel htmlFor="draft-source">{t("draft.fieldSource")}</FieldLabel>
                <Select
                  items={recipeItems}
                  value={field.state.value}
                  onValueChange={(next) => {
                    if (next) field.handleChange(next as RecipeKey)
                  }}
                >
                  <SelectTrigger id="draft-source" className="w-full">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectGroup>
                      {recipeItems.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                          {item.label}
                        </SelectItem>
                      ))}
                    </SelectGroup>
                  </SelectContent>
                </Select>
              </Field>
            )}
          </form.Field>

          <form.Field name="servings">
            {(field) => {
              const invalid = field.state.meta.isTouched && field.state.meta.errors.length > 0
              return (
                <Field data-invalid={invalid || undefined}>
                  <FieldLabel htmlFor="draft-servings">{t("draft.fieldServings")}</FieldLabel>
                  <Input
                    id="draft-servings"
                    type="number"
                    min={1}
                    max={12}
                    value={field.state.value}
                    onBlur={field.handleBlur}
                    onChange={(e) => field.handleChange(Number(e.target.value))}
                    aria-invalid={invalid || undefined}
                  />
                  {invalid && <FieldError errors={normalizeErrors(field.state.meta.errors)} />}
                </Field>
              )
            }}
          </form.Field>
        </div>

        <form.Field name="proposedDiff">
          {(field) => {
            const invalid = field.state.meta.isTouched && field.state.meta.errors.length > 0
            return (
              <Field data-invalid={invalid || undefined}>
                <FieldLabel htmlFor="draft-diff">{t("draft.fieldDiff")}</FieldLabel>
                <Textarea
                  id="draft-diff"
                  value={field.state.value}
                  onBlur={field.handleBlur}
                  onChange={(e) => field.handleChange(e.target.value)}
                  placeholder={t("draft.fieldDiffPlaceholder")}
                  aria-invalid={invalid || undefined}
                />
                {invalid && <FieldError errors={normalizeErrors(field.state.meta.errors)} />}
              </Field>
            )
          }}
        </form.Field>

        <form.Field name="originPolicy">
          {(field) => {
            const invalid = field.state.meta.isTouched && field.state.meta.errors.length > 0
            return (
              <Field data-invalid={invalid || undefined}>
                <FieldLabel htmlFor="draft-origin">{t("draft.fieldOrigin")}</FieldLabel>
                <Input
                  id="draft-origin"
                  value={field.state.value}
                  onBlur={field.handleBlur}
                  onChange={(e) => field.handleChange(e.target.value)}
                  placeholder={t("draft.fieldOriginPlaceholder")}
                  aria-invalid={invalid || undefined}
                />
                {invalid && <FieldError errors={normalizeErrors(field.state.meta.errors)} />}
              </Field>
            )
          }}
        </form.Field>

        <div className="flex flex-wrap justify-end gap-2.5 pt-2">
          {onCancel && (
            <Button type="button" variant="outline" onClick={onCancel}>
              {t("draft.cancel")}
            </Button>
          )}
          <form.Subscribe selector={(state) => state.isSubmitting}>
            {(isSubmitting) => (
              <Button type="submit" variant="tactile-primary" disabled={isSubmitting || createDraft.isPending}>
                <PaperPlaneTiltIcon data-icon="inline-start" />
                {t("draft.submit")}
              </Button>
            )}
          </form.Subscribe>
        </div>
      </FieldGroup>
    </form>
  )
}
