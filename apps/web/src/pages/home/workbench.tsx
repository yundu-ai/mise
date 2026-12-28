import { ArrowRightIcon, MinusIcon, PlusIcon } from "@phosphor-icons/react"
import { useQuery } from "@tanstack/react-query"
import { Link } from "@tanstack/react-router"
import { cn } from "cn"
import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Checkbox } from "@/components/ui/checkbox"
import { Skeleton } from "@/components/ui/skeleton"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { formatScaledAmount } from "@/lib/data/catalog"
import { recipesQueryOptions } from "@/lib/data/queries"
import { pickText, type WorkbenchRecipeKey } from "@/lib/schemas/recipe"
import { kitchenActions, kitchenSelectors, useKitchenStore } from "@/stores/kitchen"
import { preferencesSelectors, usePreferencesStore } from "@/stores/preferences"

const WORKBENCH_KEYS: readonly WorkbenchRecipeKey[] = ["lionhead", "pumpkin", "vongole"] as const

export function WorkbenchSection() {
  const { t } = useTranslation("home")
  const { t: tCommon } = useTranslation("common")
  const locale = usePreferencesStore(preferencesSelectors.locale)

  const { data: recipes, isLoading } = useQuery(recipesQueryOptions)
  const activeRecipeKey = useKitchenStore(kitchenSelectors.activeRecipeKey)
  const servings = useKitchenStore(kitchenSelectors.servings)
  const checkedIngredients = useKitchenStore(kitchenSelectors.checkedIngredients)

  const workbenchRecipes = (recipes ?? []).filter((r): r is typeof r & { key: WorkbenchRecipeKey } =>
    (WORKBENCH_KEYS as readonly string[]).includes(r.key),
  )
  const activeRecipe = workbenchRecipes.find((r) => r.key === activeRecipeKey) ?? workbenchRecipes[0]

  const ratio = activeRecipe ? servings / activeRecipe.baseServings : 1
  const ratioLabel = Number.isInteger(ratio) ? String(ratio) : ratio.toFixed(1)

  return (
    <section
      id="scaling"
      aria-labelledby="scaling-title"
      className="border-b border-hairline bg-background py-[clamp(56px,7vw,108px)]"
    >
      <div className="mise-container">
        <div className="mb-[clamp(28px,4vw,48px)] flex flex-wrap items-end justify-between gap-5">
          <h2 id="scaling-title" className="m-0 type-section-title">
            {t("workbench.title")}
          </h2>
          <p className="m-0 max-w-[46ch] text-base text-muted-foreground">{t("workbench.desc")}</p>
        </div>

        <div id="workbench" className="overflow-hidden rounded-2xl border border-hairline bg-card shadow-tactile-lg">
          <div className="flex flex-wrap items-center justify-between gap-4 border-b border-hairline bg-muted px-4 py-4 md:px-6 md:py-5">
            <ToggleGroup
              value={[activeRecipeKey]}
              onValueChange={(next) => {
                const key = next[0] as WorkbenchRecipeKey | undefined
                if (!key) return
                const found = workbenchRecipes.find((r) => r.key === key)
                kitchenActions.selectRecipe(key, found?.baseServings ?? 2)
              }}
              variant="tactile"
              size="sm"
              spacing={2}
              className="flex-wrap"
              aria-label={t("workbench.selectRecipeAria")}
            >
              {workbenchRecipes.map((recipe) => (
                <ToggleGroupItem key={recipe.id} value={recipe.key}>
                  {pickText(recipe.name, locale)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>

            <div className="inline-flex items-center gap-3">
              <span className="text-sm text-muted-foreground">{t("workbench.targetServings")}</span>
              <div className="inline-flex h-11 items-center overflow-hidden rounded-4xl border border-hairline bg-card shadow-tactile-sm">
                <Button
                  variant="ghost"
                  size="icon"
                  className="h-full rounded-none"
                  onClick={() => kitchenActions.stepServings(-1)}
                  disabled={servings <= 1}
                  aria-label={t("workbench.decAria")}
                >
                  <MinusIcon weight="bold" />
                </Button>
                <span
                  aria-live="polite"
                  className="min-w-20 border-x border-border px-2.5 text-center text-[15px] font-bold tabular-nums"
                >
                  {tCommon("units.servings", { count: servings })}
                </span>
                <Button
                  variant="ghost"
                  size="icon"
                  className="h-full rounded-none"
                  onClick={() => kitchenActions.stepServings(1)}
                  disabled={servings >= 12}
                  aria-label={t("workbench.incAria")}
                >
                  <PlusIcon weight="bold" />
                </Button>
              </div>
            </div>
          </div>

          {isLoading || !activeRecipe ? (
            <div className="grid grid-cols-1 gap-6 p-7 lg:grid-cols-2">
              <Skeleton className="h-48 w-full rounded-xl" />
              <Skeleton className="h-48 w-full rounded-xl" />
            </div>
          ) : (
            <div className="grid grid-cols-1 lg:grid-cols-[1.2fr_0.8fr]">
              <div className="border-b border-hairline px-5 py-6 lg:border-r lg:border-b-0 lg:px-7 lg:py-7">
                <div className="mb-3.5 flex items-baseline justify-between gap-3 text-sm font-semibold">
                  <strong>
                    {t("workbench.scaledCaption", {
                      name: pickText(activeRecipe.name, locale),
                    })}
                  </strong>
                  <span className="font-normal text-muted-foreground">
                    {t("workbench.ratioNote", {
                      base: activeRecipe.baseServings,
                      ratio: ratioLabel,
                    })}
                  </span>
                </div>

                <ul className="m-0 list-none p-0">
                  {activeRecipe.scaled.map((item) => {
                    const done = Boolean(checkedIngredients[item.id])
                    return (
                      <li
                        key={item.id}
                        className="flex items-center justify-between gap-3 border-b border-hairline py-3.5 last:border-b-0"
                      >
                        <label htmlFor={item.id} className="inline-flex cursor-pointer items-center gap-3">
                          <Checkbox
                            id={item.id}
                            checked={done}
                            onCheckedChange={() => kitchenActions.toggleIngredient(item.id)}
                            className="size-5 rounded-full border-hairline data-checked:border-sage data-checked:bg-sage"
                          />
                          <span
                            className={cn(
                              "text-[15px] transition-colors",
                              done && "text-muted-foreground line-through",
                            )}
                          >
                            {pickText(item.name, locale)}
                          </span>
                        </label>

                        <span className="font-bold text-primary tabular-nums">
                          {formatScaledAmount(item.amount * ratio)} {pickText(item.unit, locale)}
                        </span>
                      </li>
                    )
                  })}
                </ul>
              </div>

              <div className="flex flex-col justify-between gap-6 bg-background/65 px-5 py-6 lg:px-7 lg:py-7">
                <div>
                  <div className="mb-3.5 flex items-baseline justify-between gap-3 text-sm font-semibold">
                    <strong>{t("workbench.fixedCaption")}</strong>
                    <span className="font-normal text-muted-foreground">{t("workbench.fixedSub")}</span>
                  </div>

                  <ul className="m-0 list-none p-0">
                    {activeRecipe.fixed.map((item) => (
                      <li
                        key={item.id}
                        className="flex items-center justify-between gap-3 border-b border-hairline py-3.5 last:border-b-0"
                      >
                        <span className="text-[15px]">{pickText(item.name, locale)}</span>
                        <Badge variant="sage-soft">{pickText(item.note, locale)}</Badge>
                      </li>
                    ))}
                  </ul>
                </div>

                <div className="flex justify-end">
                  <Button
                    variant="tactile"
                    size="sm"
                    render={<Link to="/studio" search={{ servings }} />}
                    nativeButton={false}
                  >
                    {t("workbench.openStudio")}
                    <ArrowRightIcon data-icon="inline-end" />
                  </Button>
                </div>
              </div>
            </div>
          )}
        </div>
      </div>
    </section>
  )
}
