import { ArrowRightIcon, CheckCircleIcon, SparkleIcon } from "@phosphor-icons/react"
import { Link } from "@tanstack/react-router"
import { cn } from "cn"
import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"

import { SectionArc } from "./arc"

const FLOAT_CLASSES: Record<string, string> = {
  "fc-lionhead": "top-[18%] left-[3%] bg-card",
  "fc-vongole": "top-[10%] right-[4%] bg-sage-soft",
  "fc-pumpkin": "bottom-[8%] left-[20%] bg-honey",
  "fc-slow": "right-[7%] bottom-[14%] bg-card",
}

interface ClosingSectionProps {
  onAnchorClick: (hash: string) => void
}

export function ClosingSection({ onAnchorClick }: ClosingSectionProps) {
  const { t } = useTranslation("home")

  const platforms = t("closing.platforms", { returnObjects: true }) as string[]
  const floatCards = t("closing.floatCards", { returnObjects: true }) as Array<{
    id: string
    title: string
    meta: string
  }>

  return (
    <section
      id="start"
      data-arc
      data-closing-section
      aria-labelledby="closing-title"
      className="relative overflow-visible border-b border-hairline bg-terracotta-soft pt-[clamp(72px,8.5vw,120px)] pb-[clamp(60px,7vw,96px)]"
    >
      <SectionArc fillClassName="fill-terracotta-soft" />

      <div className="pointer-events-none absolute inset-0 z-1 hidden overflow-hidden md:block" aria-hidden="true">
        {floatCards.map((card) => (
          <div
            key={card.id}
            data-float-card={card.id}
            className={cn(
              "absolute flex w-[clamp(170px,17vw,250px)] flex-col gap-0.5 rounded-2xl border border-hairline px-4.5 py-4 text-[13px] text-muted-foreground shadow-tactile",
              FLOAT_CLASSES[card.id],
            )}
          >
            <strong className="font-serif text-[1.1rem] text-foreground">{card.title}</strong>
            <span>{card.meta}</span>
          </div>
        ))}
      </div>

      <div className="relative z-2 mise-container flex flex-col items-center gap-5 text-center">
        <img src="/assets/logo/symbol-color.svg" alt={t("closing.logoAlt")} width={60} height={60} />

        <h2
          id="closing-title"
          className="m-0 max-w-[18ch] font-serif text-[clamp(2rem,4vw,3.4rem)] leading-[1.18] font-bold text-balance"
        >
          {t("closing.titleBefore")}
          <span className="whitespace-nowrap">{t("closing.titleNoWrap")}</span>
        </h2>

        <p className="m-0 max-w-[46ch] text-center text-base text-muted-foreground">{t("closing.desc")}</p>

        <div className="flex flex-wrap items-center justify-center gap-2.5">
          {platforms.map((label) => (
            <Badge key={label} variant="outline" className="h-8 px-3.5 text-sm shadow-tactile-xs">
              <CheckCircleIcon data-icon="inline-start" weight="duotone" />
              {label}
            </Badge>
          ))}
        </div>

        <div className="mt-2 flex flex-wrap items-center justify-center gap-3.5">
          <Button variant="tactile-primary" size="cook" render={<Link to="/studio" />} nativeButton={false}>
            <SparkleIcon data-icon="inline-start" />
            {t("closing.tryStudio")}
            <ArrowRightIcon data-icon="inline-end" />
          </Button>
          <Button
            variant="tactile"
            size="cook"
            render={
              <a
                href="#top"
                aria-label={t("closing.backTop")}
                onClick={(e) => {
                  e.preventDefault()
                  onAnchorClick("#top")
                }}
              />
            }
            nativeButton={false}
          >
            {t("closing.backTop")}
          </Button>
          <Button
            variant="tactile"
            size="cook"
            render={
              <a
                href="#scaling"
                aria-label={t("closing.retryScale")}
                onClick={(e) => {
                  e.preventDefault()
                  onAnchorClick("#scaling")
                }}
              />
            }
            nativeButton={false}
          >
            {t("closing.retryScale")}
          </Button>
        </div>
      </div>
    </section>
  )
}
