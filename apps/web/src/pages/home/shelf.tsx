import { useGSAP } from "@gsap/react"
import { CaretDownIcon, CaretUpIcon } from "@phosphor-icons/react"
import { cn } from "cn"
import { gsap } from "gsap"
import { useRef } from "react"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import type { CollectionKey } from "@/lib/schemas/recipe"
import { kitchenActions, kitchenSelectors, useKitchenStore } from "@/stores/kitchen"

interface ShelfCardData {
  key: CollectionKey
  cardSurface: string
  baseClass: string
  hoverClass: string
  baseIcons: Array<{ id: string; href: string; x: number; y: number; size: number }>
  hoverIcons: Array<{ id: string; href: string; x: number; y: number; size: number }>
}

const SHELF_CARDS: readonly ShelfCardData[] = [
  {
    key: "slow",
    cardSurface: "bg-card",
    baseClass: "bg-card",
    hoverClass: "bg-primary [--c1:#fffdf8] [--c3:#f6e3b0] [--c4:#f4d27a]",
    baseIcons: [
      { id: "slow-b-garlic", href: "#i-garlic", x: 30, y: 40, size: 110 },
      { id: "slow-b-leaf", href: "#i-leaf", x: 150, y: 20, size: 130 },
      { id: "slow-b-spark", href: "#i-spark", x: 260, y: 140, size: 34 },
    ],
    hoverIcons: [
      { id: "slow-h-chili", href: "#i-chili", x: 170, y: 30, size: 130 },
      { id: "slow-h-lemon", href: "#i-lemon", x: 40, y: 50, size: 100 },
    ],
  },
  {
    key: "quick",
    cardSurface: "bg-sage-soft",
    baseClass: "bg-[#f1f5f1]",
    hoverClass: "bg-[#e0a93b] [--c1:#fffdf8] [--c3:#c25938]",
    baseIcons: [
      { id: "quick-b-lemon", href: "#i-lemon", x: 40, y: 40, size: 120 },
      { id: "quick-b-leaf", href: "#i-leaf", x: 170, y: 40, size: 110 },
      { id: "quick-b-spark", href: "#i-spark", x: 270, y: 24, size: 30 },
    ],
    hoverIcons: [
      { id: "quick-h-garlic", href: "#i-garlic", x: 150, y: 30, size: 120 },
      { id: "quick-h-pepper", href: "#i-pepper", x: 40, y: 60, size: 90 },
    ],
  },
  {
    key: "roast",
    cardSurface: "bg-terracotta-soft",
    baseClass: "bg-[#fbebe3]",
    hoverClass: "bg-sage [--c1:#fffdf8] [--c2:#dfe8e1]",
    baseIcons: [
      { id: "roast-b-chili", href: "#i-chili", x: 40, y: 40, size: 120 },
      { id: "roast-b-pepper", href: "#i-pepper", x: 190, y: 50, size: 100 },
      { id: "roast-b-spark", href: "#i-spark", x: 150, y: 150, size: 30 },
    ],
    hoverIcons: [
      { id: "roast-h-leaf", href: "#i-leaf", x: 30, y: 30, size: 130 },
      { id: "roast-h-garlic", href: "#i-garlic", x: 190, y: 40, size: 100 },
    ],
  },
]

function ShelfCard({ card, motionOn }: { card: ShelfCardData; motionOn: boolean }) {
  const { t } = useTranslation("home")
  const openLogs = useKitchenStore(kitchenSelectors.openLogs)
  const isOpen = openLogs[card.key]

  const cardRef = useRef<HTMLElement>(null)
  const hoverRef = useRef<HTMLDivElement>(null)

  useGSAP(
    (_context, contextSafe) => {
      if (!motionOn || !cardRef.current || !hoverRef.current || !contextSafe) return
      const finePointer = window.matchMedia("(hover: hover) and (pointer: fine)").matches
      if (!finePointer) return

      const cardEl = cardRef.current
      const hoverEl = hoverRef.current
      gsap.set(hoverEl, { "--r1": "0px", "--r2": "0px", "--r3": "0px" })
      const tl = gsap.timeline({ paused: true })
      ;(["--r1", "--r2", "--r3"] as const).forEach((variable, idx) => {
        tl.to(hoverEl, { [variable]: "520px", duration: 1, ease: "power3.inOut" }, idx * 0.07)
      })

      const onEnter = contextSafe(() => {
        tl.reversed(false)
        tl.play()
      })
      const onLeave = contextSafe(() => {
        tl.reversed(true)
        tl.resume()
      })
      cardEl.addEventListener("mouseenter", onEnter)
      cardEl.addEventListener("mouseleave", onLeave)
      return () => {
        cardEl.removeEventListener("mouseenter", onEnter)
        cardEl.removeEventListener("mouseleave", onLeave)
      }
    },
    { scope: cardRef, dependencies: [motionOn] },
  )

  return (
    <article
      ref={cardRef}
      className={cn(
        "flex flex-col justify-start gap-5 border-b border-hairline p-[clamp(28px,3.5vw,44px)] last:border-b-0 lg:min-h-[360px] lg:border-r lg:border-b-0 lg:last:border-r-0",
        card.cardSurface,
      )}
    >
      <div className="relative aspect-16/10 overflow-hidden rounded-[18px] border border-hairline [--r1:0px] [--r2:0px] [--r3:0px]">
        <div className={cn("absolute inset-0", card.baseClass)}>
          <svg viewBox="0 0 320 200" className="block size-full overflow-visible" aria-hidden="true">
            {card.baseIcons.map((ic) => (
              <use key={ic.id} href={ic.href} x={ic.x} y={ic.y} width={ic.size} height={ic.size} />
            ))}
          </svg>
        </div>
        <div
          ref={hoverRef}
          className={cn("absolute inset-0 mask-triple-circle in-[.is-reduced]:hidden", card.hoverClass)}
        >
          <svg viewBox="0 0 320 200" className="block size-full overflow-visible" aria-hidden="true">
            {card.hoverIcons.map((ic) => (
              <use key={ic.id} href={ic.href} x={ic.x} y={ic.y} width={ic.size} height={ic.size} />
            ))}
          </svg>
        </div>
      </div>

      <div>
        <h3 className="m-0 mb-2.5 font-serif text-[clamp(1.45rem,2.2vw,1.95rem)] leading-tight font-bold">
          {t(`shelf.cards.${card.key}.title`)}
        </h3>
        <p className="m-0 text-[15px] text-muted-foreground">{t(`shelf.cards.${card.key}.desc`)}</p>
      </div>

      <div className="mt-auto flex flex-col gap-4">
        <div className="border-y border-hairline/25 py-3 text-[13px] text-foreground">
          {t(`shelf.cards.${card.key}.meta`)}
        </div>

        <div>
          <Button
            variant="tactile"
            size="lg"
            aria-expanded={isOpen}
            onClick={() => kitchenActions.toggleCookLog(card.key)}
          >
            {isOpen ? t("shelf.hideLog") : t("shelf.viewLog")}
            {isOpen ? <CaretUpIcon data-icon="inline-end" /> : <CaretDownIcon data-icon="inline-end" />}
          </Button>
        </div>

        {isOpen && (
          <div className="rounded-sm border border-hairline bg-card px-4 py-3.5 text-sm leading-relaxed">
            <strong className="block">{t(`shelf.cards.${card.key}.logHead`)}</strong>
            <span className="text-muted-foreground">{t(`shelf.cards.${card.key}.logBody`)}</span>
          </div>
        )}
      </div>
    </article>
  )
}

export function ShelfSection({ motionOn }: { motionOn: boolean }) {
  const { t } = useTranslation("home")

  return (
    <section id="shelf" aria-labelledby="shelf-title" className="border-b border-hairline bg-background">
      <div className="mise-container pt-[clamp(44px,6vw,76px)] pb-7">
        <div className="flex flex-wrap items-end justify-between gap-5">
          <h2 id="shelf-title" className="m-0 type-section-title">
            {t("shelf.title")}
          </h2>
          <p className="m-0 max-w-[46ch] text-base text-muted-foreground">{t("shelf.desc")}</p>
        </div>
      </div>

      <div className="grid grid-cols-1 border-t border-hairline lg:grid-cols-3">
        {SHELF_CARDS.map((card) => (
          <ShelfCard key={card.key} card={card} motionOn={motionOn} />
        ))}
      </div>
    </section>
  )
}
