import { ArrowCounterClockwiseIcon, ArrowLeftIcon, ArrowRightIcon, PauseIcon, PlayIcon } from "@phosphor-icons/react"
import { useQuery } from "@tanstack/react-query"
import { useEffect } from "react"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { recipesQueryOptions } from "@/lib/data/queries"
import { pickText } from "@/lib/schemas/recipe"
import { type BurnerId, formatMMSS, kitchenActions, kitchenSelectors, useKitchenStore } from "@/stores/kitchen"
import { preferencesSelectors, usePreferencesStore } from "@/stores/preferences"

import { SectionArc } from "./arc"

const OUTER_RADIUS = 108
const INNER_RADIUS = 84
const OUTER_CIRC = 2 * Math.PI * OUTER_RADIUS
const INNER_CIRC = 2 * Math.PI * INNER_RADIUS

export function CookingSection() {
  const { t } = useTranslation("home")
  const locale = usePreferencesStore(preferencesSelectors.locale)

  const { data: recipes } = useQuery(recipesQueryOptions)
  const activeBurner = useKitchenStore(kitchenSelectors.activeBurner)
  const timers = useKitchenStore(kitchenSelectors.timers)
  const stepIdx = useKitchenStore(kitchenSelectors.stepIdx)

  const lionhead = recipes?.find((r) => r.key === "lionhead")
  const steps = lionhead?.steps ?? []
  const currentStep = steps[stepIdx]

  useEffect(() => {
    const id = window.setInterval(() => {
      kitchenActions.tickTimers()
    }, 1000)
    return () => window.clearInterval(id)
  }, [])

  const activeTimer = timers[activeBurner]
  const outerOffset = OUTER_CIRC * (1 - timers.pot.remaining / timers.pot.total)
  const innerOffset = INNER_CIRC * (1 - timers.oven.remaining / timers.oven.total)
  const activeLabel = activeBurner === "pot" ? t("cooking.potLabel") : t("cooking.ovenLabel")
  const statusLabel = activeTimer.running ? t("cooking.running") : t("cooking.ready")

  return (
    <section
      id="cooking"
      data-arc
      aria-labelledby="cooking-title"
      className="dark relative border-b border-border bg-background py-[clamp(64px,8vw,118px)] text-foreground"
    >
      <SectionArc fillClassName="fill-background" />

      <div className="mise-container">
        <div className="mb-[clamp(28px,4vw,48px)] flex flex-wrap items-end justify-between gap-5">
          <h2 id="cooking-title" className="m-0 type-section-title">
            {t("cooking.title")}
          </h2>
          <p className="m-0 max-w-[46ch] text-base text-muted-foreground">{t("cooking.desc")}</p>
        </div>

        <div className="grid grid-cols-1 items-stretch gap-[clamp(24px,4vw,48px)] lg:grid-cols-[0.95fr_1.05fr]">
          <div className="flex flex-col justify-between gap-6 rounded-2xl border border-border bg-card p-[clamp(24px,3vw,36px)]">
            <div className="flex flex-col items-center gap-4">
              <svg
                className="h-auto w-[min(290px,100%)]"
                viewBox="0 0 260 260"
                role="img"
                aria-label={t("cooking.dialAria")}
              >
                <circle cx="130" cy="130" r={OUTER_RADIUS} fill="none" stroke="var(--secondary)" strokeWidth="10" />
                <circle
                  cx="130"
                  cy="130"
                  r={OUTER_RADIUS}
                  fill="none"
                  stroke="var(--primary)"
                  strokeWidth="10"
                  strokeLinecap="round"
                  strokeDasharray={OUTER_CIRC}
                  strokeDashoffset={outerOffset}
                  transform="rotate(-90 130 130)"
                  className="transition-[stroke-dashoffset] duration-300 ease-linear"
                />
                <circle cx="130" cy="130" r={INNER_RADIUS} fill="none" stroke="var(--secondary)" strokeWidth="10" />
                <circle
                  cx="130"
                  cy="130"
                  r={INNER_RADIUS}
                  fill="none"
                  stroke="var(--sage)"
                  strokeWidth="8"
                  strokeLinecap="round"
                  strokeDasharray={INNER_CIRC}
                  strokeDashoffset={innerOffset}
                  transform="rotate(-90 130 130)"
                  className="transition-[stroke-dashoffset] duration-300 ease-linear"
                />
                <text
                  x="130"
                  y="132"
                  textAnchor="middle"
                  className="fill-foreground font-sans text-[38px] font-bold tabular-nums"
                >
                  {formatMMSS(activeTimer.remaining)}
                </text>
                <text x="130" y="156" textAnchor="middle" className="fill-muted-foreground font-sans text-[13px]">
                  {activeLabel} · {statusLabel}
                </text>
              </svg>

              <ToggleGroup
                value={[activeBurner]}
                onValueChange={(next) => {
                  const burner = next[0] as BurnerId | undefined
                  if (burner) kitchenActions.selectBurner(burner)
                }}
                variant="burner"
                size="sm"
                spacing={2}
                className="flex-wrap justify-center"
                aria-label={t("cooking.burnerGroupAria")}
              >
                <ToggleGroupItem value="pot">{t("cooking.potChip")}</ToggleGroupItem>
                <ToggleGroupItem value="oven">{t("cooking.ovenChip")}</ToggleGroupItem>
              </ToggleGroup>

              <div className="flex justify-center gap-3">
                <Button variant="tactile-primary" size="cook" onClick={() => kitchenActions.toggleActiveTimer()}>
                  {activeTimer.running ? (
                    <PauseIcon data-icon="inline-start" weight="fill" />
                  ) : (
                    <PlayIcon data-icon="inline-start" weight="fill" />
                  )}
                  {activeTimer.running ? t("cooking.pause") : t("cooking.start")}
                </Button>
                <Button variant="tactile" size="cook" onClick={() => kitchenActions.resetActiveTimer()}>
                  <ArrowCounterClockwiseIcon data-icon="inline-start" />
                  {t("cooking.reset")}
                </Button>
              </div>
            </div>

            <div
              aria-live="polite"
              className="flex flex-wrap items-center justify-between gap-2.5 rounded-4xl border border-border bg-timer-tray px-4 py-3 text-[13px] text-muted-foreground"
            >
              <span>{t("cooking.trayLabel")}</span>
              <span>
                {t("cooking.potShort")}{" "}
                <strong className="text-primary tabular-nums">{formatMMSS(timers.pot.remaining)}</strong> ·{" "}
                {t("cooking.ovenShort")}{" "}
                <strong className="text-primary tabular-nums">{formatMMSS(timers.oven.remaining)}</strong>
              </span>
            </div>
          </div>

          <div className="flex flex-col justify-between gap-6 rounded-2xl border border-border bg-card p-[clamp(24px,3vw,36px)]">
            <div className="flex items-center justify-between border-b border-border pb-3.5 text-sm text-muted-foreground">
              <span>
                {t("cooking.stepCounter", {
                  current: stepIdx + 1,
                  total: Math.max(steps.length, 1),
                })}
              </span>
              <span>{t("cooking.stepSubtitle")}</span>
            </div>

            <div className="flex flex-1 flex-col justify-center gap-4 py-3">
              {currentStep && (
                <>
                  <h3 className="m-0 font-serif text-[clamp(1.5rem,2.5vw,2.1rem)] leading-snug font-bold text-foreground">
                    {pickText(currentStep.title, locale)}
                  </h3>
                  <p className="m-0 text-[clamp(1.05rem,1.4vw,1.2rem)] leading-[1.8] text-muted-foreground">
                    {pickText(currentStep.text, locale)}
                  </p>
                </>
              )}
            </div>

            <div className="flex items-center justify-between gap-3 border-t border-border pt-4">
              <Button
                variant="tactile"
                size="cook"
                disabled={stepIdx === 0}
                onClick={() => kitchenActions.stepCookingReader(-1, steps.length)}
              >
                <ArrowLeftIcon data-icon="inline-start" />
                {t("cooking.prevStep")}
              </Button>
              <Button
                variant="tactile-primary"
                size="cook"
                disabled={stepIdx >= steps.length - 1}
                onClick={() => kitchenActions.stepCookingReader(1, steps.length)}
              >
                {t("cooking.nextStep")}
                <ArrowRightIcon data-icon="inline-end" />
              </Button>
            </div>
          </div>
        </div>
      </div>
    </section>
  )
}
