import { ArrowDownIcon, ArrowsDownUpIcon, ArrowUpIcon, CookingPotIcon } from "@phosphor-icons/react"
import {
  createColumnHelper,
  createSortedRowModel,
  rowSortingFeature,
  sortFn_alphanumeric,
  sortFn_basic,
  tableFeatures,
  useTable,
} from "@tanstack/react-table"
import type { TFunction } from "i18next"
import { useMemo } from "react"
import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { formatScaledAmount } from "@/lib/data/catalog"
import type { Locale } from "@/lib/i18n"
import { pickText, type StarterRecipe } from "@/lib/schemas/recipe"
import { preferencesSelectors, usePreferencesStore } from "@/stores/preferences"

const features = tableFeatures({
  rowSortingFeature,
  sortedRowModel: createSortedRowModel(),
  sortFns: {
    alphanumeric: sortFn_alphanumeric,
    basic: sortFn_basic,
  },
})

const columnHelper = createColumnHelper<typeof features, StarterRecipe>()

interface BuildColumnsParams {
  locale: Locale
  t: TFunction<"studio">
  tCommon: TFunction<"common">
  targetServings: number
}

function buildRecipeColumns({ locale, t, tCommon, targetServings }: BuildColumnsParams) {
  return columnHelper.columns([
    columnHelper.accessor((row) => pickText(row.name, locale), {
      id: "name",
      header: t("colName"),
      cell: (info) => <span className="font-serif text-base font-bold text-foreground">{info.getValue()}</span>,
    }),
    columnHelper.accessor("collection", {
      header: t("colCollection"),
      cell: (info) => {
        const col = info.getValue()
        const variant = col === "slow" ? "outline" : col === "quick" ? "sage-soft" : "terracotta"
        return <Badge variant={variant}>{t(`collections.${col}`)}</Badge>
      },
    }),
    columnHelper.accessor("cookMinutes", {
      header: t("colTime"),
      cell: (info) => (
        <span className="font-medium tabular-nums">{tCommon("units.minutes", { count: info.getValue() })}</span>
      ),
    }),
    columnHelper.accessor(
      (row) => {
        const ratio = targetServings / row.baseServings
        const totalGrams = row.scaled.reduce((acc, item) => acc + item.amount * ratio, 0)
        return Math.round(totalGrams * 10) / 10
      },
      {
        id: "scaledTotal",
        header: t("colServings"),
        cell: (info) => {
          const row = info.row.original
          const ratio = targetServings / row.baseServings
          const first = row.scaled[0]
          return (
            <div className="flex flex-col">
              <span className="font-semibold text-primary tabular-nums">
                {tCommon("units.servings", { count: targetServings })}
              </span>
              {first && (
                <span className="text-xs text-muted-foreground tabular-nums">
                  {pickText(first.name, locale)}: {formatScaledAmount(first.amount * ratio)}{" "}
                  {pickText(first.unit, locale)}
                </span>
              )}
            </div>
          )
        },
      },
    ),
    columnHelper.accessor((row) => row.scaled.length, {
      id: "ingredientsCount",
      header: t("colScaledCount"),
      cell: (info) => {
        const row = info.row.original
        return (
          <span className="text-sm text-muted-foreground tabular-nums">
            {t("ingredientPair", {
              scaled: row.scaled.length,
              fixed: row.fixed.length,
            })}
          </span>
        )
      },
    }),
    columnHelper.accessor((row) => pickText(row.origin, locale), {
      id: "origin",
      header: t("colOrigin"),
      cell: (info) => <span className="text-sm text-muted-foreground">{info.getValue()}</span>,
    }),
    columnHelper.accessor("bundleVersion", {
      header: t("colContract"),
      cell: () => <Badge variant="secondary">{t("portableLabel")}</Badge>,
    }),
  ])
}

interface RecipeCatalogTableProps {
  recipes: StarterRecipe[]
  targetServings: number
  onResetFilters: () => void
}

export function RecipeCatalogTable({ recipes, targetServings, onResetFilters }: RecipeCatalogTableProps) {
  const { t } = useTranslation("studio")
  const { t: tCommon } = useTranslation("common")
  const locale = usePreferencesStore(preferencesSelectors.locale)

  const columns = useMemo(
    () => buildRecipeColumns({ locale, t, tCommon, targetServings }),
    [locale, t, tCommon, targetServings],
  )

  const table = useTable({
    features,
    columns,
    data: recipes,
    getRowId: (row) => row.id,
  })

  const rows = table.getRowModel().rows

  if (rows.length === 0) {
    return (
      <Empty className="rounded-xl border border-dashed border-hairline bg-background py-12">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <CookingPotIcon />
          </EmptyMedia>
          <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
          <EmptyDescription>{t("emptyDesc")}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button variant="tactile" size="sm" onClick={onResetFilters}>
            {t("resetFilters")}
          </Button>
        </EmptyContent>
      </Empty>
    )
  }

  return (
    <div className="overflow-hidden rounded-xl border border-hairline bg-card">
      <Table>
        <TableHeader>
          {table.getHeaderGroups().map((headerGroup) => (
            <TableRow key={headerGroup.id} className="border-hairline bg-muted hover:bg-muted">
              {headerGroup.headers.map((header) => {
                const sorted = header.column.getIsSorted()
                const canSort = header.column.getCanSort()
                return (
                  <TableHead key={header.id} className="h-11 px-4 text-xs font-semibold">
                    {header.isPlaceholder ? null : canSort ? (
                      <Button
                        variant="ghost"
                        size="xs"
                        className="-ml-2 font-semibold"
                        onClick={header.column.getToggleSortingHandler()}
                      >
                        <table.FlexRender header={header} />
                        {sorted === "asc" ? (
                          <ArrowUpIcon data-icon="inline-end" />
                        ) : sorted === "desc" ? (
                          <ArrowDownIcon data-icon="inline-end" />
                        ) : (
                          <ArrowsDownUpIcon data-icon="inline-end" />
                        )}
                      </Button>
                    ) : (
                      <table.FlexRender header={header} />
                    )}
                  </TableHead>
                )
              })}
            </TableRow>
          ))}
        </TableHeader>
        <TableBody>
          {rows.map((row) => (
            <TableRow key={row.id} className="border-border hover:bg-muted/45">
              {row.getAllCells().map((cell) => (
                <TableCell key={cell.id} className="px-4 py-3.5">
                  <table.FlexRender cell={cell} />
                </TableCell>
              ))}
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  )
}
