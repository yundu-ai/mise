import {
  ArrowCounterClockwiseIcon,
  ArrowLeftIcon,
  ArrowUUpLeftIcon,
  CheckIcon,
  MagnifyingGlassIcon,
  MinusIcon,
  PlusIcon,
} from "@phosphor-icons/react"
import { useQuery } from "@tanstack/react-query"
import { Link } from "@tanstack/react-router"
import { useDeferredValue, useEffect, useMemo } from "react"
import { useTranslation } from "react-i18next"

import { SiteFooter } from "@/components/site/footer"
import { SiteHeader } from "@/components/site/header"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Separator } from "@/components/ui/separator"
import { toast } from "@/components/ui/toast"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { draftsQueryOptions, recipesQueryOptions, useReviewDraftMutation } from "@/lib/data/queries"
import { type CollectionFilter, type DraftStatus, pickText, type StudioSearch } from "@/lib/schemas/recipe"
import { preferencesSelectors, usePreferencesStore } from "@/stores/preferences"

import { RecipeCatalogTable } from "./catalog-table"
import { DraftProposalForm } from "./draft-form"

const COLLECTION_FILTERS: readonly CollectionFilter[] = ["all", "slow", "quick", "roast"] as const

interface StudioPageProps {
  search: StudioSearch
  onUpdateSearch: (patch: Partial<StudioSearch>) => void
}

export function StudioPage({ search, onUpdateSearch }: StudioPageProps) {
  const { t } = useTranslation("studio")
  const { t: tCommon } = useTranslation("common")
  const { t: tHome } = useTranslation("home")
  const locale = usePreferencesStore(preferencesSelectors.locale)

  const { data: recipes = [] } = useQuery(recipesQueryOptions)
  const { data: drafts = [] } = useQuery(draftsQueryOptions)
  const reviewDraft = useReviewDraftMutation()

  const query = search.q ?? ""
  const deferredQuery = useDeferredValue(query)
  const collection: CollectionFilter = search.collection ?? "all"
  const servings = search.servings ?? 2

  useEffect(() => {
    document.title = tCommon("meta.studioTitle")
  }, [tCommon])

  const filteredRecipes = useMemo(() => {
    const q = deferredQuery.trim().toLowerCase()
    return recipes.filter((recipe) => {
      if (collection !== "all" && recipe.collection !== collection) return false
      if (!q) return true
      const haystack = [
        recipe.name["zh-CN"],
        recipe.name["en-US"],
        recipe.origin["zh-CN"],
        recipe.origin["en-US"],
        recipe.collection,
      ]
        .join(" ")
        .toLowerCase()
      return haystack.includes(q)
    })
  }, [recipes, deferredQuery, collection])

  const handleReview = async (id: string, status: DraftStatus) => {
    await reviewDraft.mutateAsync({ id, status })
    if (status === "approved") {
      toast.add({
        title: tCommon("draft.toastApprovedTitle"),
        description: tCommon("draft.toastApprovedDesc"),
        type: "success",
      })
    } else if (status === "rejected") {
      toast.add({
        title: tCommon("draft.toastRejectedTitle"),
        description: tCommon("draft.toastRejectedDesc"),
        type: "info",
      })
    }
  }

  return (
    <div className="min-h-screen bg-background text-foreground">
      <SiteHeader />

      <main className="mise-container flex flex-col gap-8 pt-[calc(var(--nav-h)+36px)] pb-20">
        <div className="flex flex-wrap items-end justify-between gap-5 border-b border-hairline pb-8">
          <div className="flex flex-col gap-2.5">
            <span className="text-xs font-semibold tracking-[0.08em] text-primary uppercase">{t("eyebrow")}</span>
            <h1 className="m-0 type-section-title">{t("title")}</h1>
            <p className="m-0 max-w-[60ch] text-base text-muted-foreground">{t("desc")}</p>
          </div>
          <Button variant="tactile" size="lg" render={<Link to="/" />} nativeButton={false}>
            <ArrowLeftIcon data-icon="inline-start" />
            {tCommon("nav.backHome")}
          </Button>
        </div>

        <Card className="border border-hairline shadow-tactile ring-0">
          <CardHeader>
            <CardTitle className="font-serif text-xl font-bold">{t("tableTitle")}</CardTitle>
            <CardDescription>{t("tableDesc")}</CardDescription>
          </CardHeader>
          <CardContent className="flex flex-col gap-5">
            <div className="flex flex-wrap items-end justify-between gap-4">
              <Field className="max-w-sm flex-1">
                <FieldLabel htmlFor="studio-search">{t("searchLabel")}</FieldLabel>
                <div className="relative flex items-center">
                  <MagnifyingGlassIcon className="pointer-events-none absolute left-3.5 size-4 text-muted-foreground" />
                  <Input
                    id="studio-search"
                    value={query}
                    onChange={(e) => onUpdateSearch({ q: e.target.value ? e.target.value : undefined })}
                    placeholder={t("searchPlaceholder")}
                    className="pl-10"
                  />
                </div>
              </Field>

              <div className="flex flex-wrap items-end gap-4">
                <div className="flex flex-col gap-2">
                  <span className="text-sm font-medium">{t("collectionLabel")}</span>
                  <ToggleGroup
                    value={[collection]}
                    onValueChange={(next) => {
                      const col = next[0] as CollectionFilter | undefined
                      if (col) onUpdateSearch({ collection: col })
                    }}
                    variant="tactile"
                    size="sm"
                    spacing={2}
                    className="flex-wrap"
                  >
                    {COLLECTION_FILTERS.map((col) => (
                      <ToggleGroupItem key={col} value={col}>
                        {t(`collections.${col}`)}
                      </ToggleGroupItem>
                    ))}
                  </ToggleGroup>
                </div>

                <div className="flex flex-col gap-2">
                  <span className="text-sm font-medium">{t("servingsLabel")}</span>
                  <div className="inline-flex h-10 items-center overflow-hidden rounded-4xl border border-hairline bg-card shadow-tactile-sm">
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      className="h-full rounded-none"
                      disabled={servings <= 1}
                      onClick={() => onUpdateSearch({ servings: Math.max(1, servings - 1) })}
                      aria-label={tHome("workbench.decAria")}
                    >
                      <MinusIcon weight="bold" />
                    </Button>
                    <span className="min-w-20 border-x border-border px-2.5 text-center text-sm font-bold tabular-nums">
                      {tCommon("units.servings", { count: servings })}
                    </span>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      className="h-full rounded-none"
                      disabled={servings >= 12}
                      onClick={() => onUpdateSearch({ servings: Math.min(12, servings + 1) })}
                      aria-label={tHome("workbench.incAria")}
                    >
                      <PlusIcon weight="bold" />
                    </Button>
                  </div>
                </div>
              </div>
            </div>

            <RecipeCatalogTable
              recipes={filteredRecipes}
              targetServings={servings}
              onResetFilters={() => onUpdateSearch({ q: undefined, collection: "all", servings: 2 })}
            />
          </CardContent>
        </Card>

        <div className="grid grid-cols-1 gap-6 lg:grid-cols-[1.15fr_0.85fr]">
          <Card className="border border-hairline shadow-tactile ring-0">
            <CardHeader>
              <CardTitle className="font-serif text-xl font-bold">{t("draftQueueTitle")}</CardTitle>
              <CardDescription>{t("draftQueueDesc")}</CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-4">
              {drafts.map((draft) => {
                const source = recipes.find((r) => r.key === draft.sourceRecipeKey)
                const badgeVariant =
                  draft.status === "approved" ? "sage" : draft.status === "rejected" ? "tactile-muted" : "terracotta"
                const statusText =
                  draft.status === "approved"
                    ? tCommon("draft.statusApproved")
                    : draft.status === "rejected"
                      ? tCommon("draft.statusRejected")
                      : tCommon("draft.statusPending")

                return (
                  <div
                    key={draft.id}
                    className="flex flex-col gap-3 rounded-xl border border-hairline bg-background p-4"
                  >
                    <div className="flex flex-wrap items-start justify-between gap-2">
                      <div>
                        <strong className="block text-base">{pickText(draft.title, locale)}</strong>
                        <span className="text-xs text-muted-foreground">
                          {source ? pickText(source.name, locale) : draft.sourceRecipeKey} ·{" "}
                          {tCommon("units.servings", { count: draft.servings })} · {draft.createdAt}
                        </span>
                      </div>
                      <Badge variant={badgeVariant}>{statusText}</Badge>
                    </div>

                    <p className="m-0 text-sm text-foreground">{pickText(draft.proposedDiff, locale)}</p>
                    <p className="m-0 text-xs text-muted-foreground">{pickText(draft.originPolicy, locale)}</p>

                    <Separator />

                    <div className="flex flex-wrap gap-2">
                      {draft.status === "pending" ? (
                        <>
                          <Button
                            variant="tactile-sage"
                            size="sm"
                            disabled={reviewDraft.isPending}
                            onClick={() => void handleReview(draft.id, "approved")}
                          >
                            <CheckIcon data-icon="inline-start" weight="bold" />
                            {tCommon("draft.approve")}
                          </Button>
                          <Button
                            variant="tactile"
                            size="sm"
                            disabled={reviewDraft.isPending}
                            onClick={() => void handleReview(draft.id, "rejected")}
                          >
                            <ArrowUUpLeftIcon data-icon="inline-start" />
                            {tCommon("draft.reject")}
                          </Button>
                        </>
                      ) : (
                        <Button
                          variant="tactile"
                          size="sm"
                          disabled={reviewDraft.isPending}
                          onClick={() => void handleReview(draft.id, "pending")}
                        >
                          <ArrowCounterClockwiseIcon data-icon="inline-start" />
                          {tCommon("draft.resetDemo")}
                        </Button>
                      )}
                    </div>
                  </div>
                )
              })}
            </CardContent>
          </Card>

          <Card className="border border-hairline shadow-tactile ring-0">
            <CardHeader>
              <CardTitle className="font-serif text-xl font-bold">{t("composerTitle")}</CardTitle>
              <CardDescription>{t("composerDesc")}</CardDescription>
            </CardHeader>
            <CardContent>
              <DraftProposalForm />
            </CardContent>
          </Card>
        </div>
      </main>

      <SiteFooter />
    </div>
  )
}
