import { ArrowsClockwiseIcon, ScalesIcon, ShieldCheckIcon, TimerIcon } from "@phosphor-icons/react"
import { cn } from "cn"
import type { ComponentType, CSSProperties } from "react"
import { useTranslation } from "react-i18next"

import { SectionArc } from "./arc"

type AngleStyle = CSSProperties & { "--a": string }

interface OrbitCardConfig {
  id: string
  angle: string
  surfaceClass: string
  icon: ComponentType<{ className?: string; weight?: "regular" | "duotone" | "bold" }>
  titleKey: "orbit.cards.scaleTitle" | "orbit.cards.timerTitle" | "orbit.cards.aiTitle" | "orbit.cards.syncTitle"
  descKey: "orbit.cards.scaleDesc" | "orbit.cards.timerDesc" | "orbit.cards.aiDesc" | "orbit.cards.syncDesc"
}

const ORBIT_CARDS: readonly OrbitCardConfig[] = [
  {
    id: "scale",
    angle: "36deg",
    surfaceClass: "bg-card",
    icon: ScalesIcon,
    titleKey: "orbit.cards.scaleTitle",
    descKey: "orbit.cards.scaleDesc",
  },
  {
    id: "timer",
    angle: "70deg",
    surfaceClass: "bg-sage-soft",
    icon: TimerIcon,
    titleKey: "orbit.cards.timerTitle",
    descKey: "orbit.cards.timerDesc",
  },
  {
    id: "ai",
    angle: "104deg",
    surfaceClass: "bg-terracotta-soft",
    icon: ShieldCheckIcon,
    titleKey: "orbit.cards.aiTitle",
    descKey: "orbit.cards.aiDesc",
  },
  {
    id: "sync",
    angle: "138deg",
    surfaceClass: "bg-honey",
    icon: ArrowsClockwiseIcon,
    titleKey: "orbit.cards.syncTitle",
    descKey: "orbit.cards.syncDesc",
  },
]

const SPOKE_CLASS =
  "absolute top-0 left-0 size-0 rotate-(--a) in-[.is-reduced]:static in-[.is-reduced]:size-auto in-[.is-reduced]:rotate-0"
const RIM_ITEM_CLASS =
  "absolute bottom-(--R) left-0 -translate-x-1/2 in-[.is-reduced]:static in-[.is-reduced]:w-auto in-[.is-reduced]:translate-x-0"

export function OrbitSection() {
  const { t } = useTranslation("home")

  return (
    <section
      id="orbit"
      data-arc
      aria-label={t("orbit.aria")}
      className="relative z-1 h-svh bg-background [--R:60svh] [--cy:94svh] in-[.is-reduced]:h-auto in-[.is-reduced]:py-[clamp(56px,8vw,96px)] md:[--R:62svh] md:[--cy:96svh]"
    >
      <SectionArc fillClassName="fill-background" />

      <div className="absolute inset-0 overflow-hidden in-[.is-reduced]:static in-[.is-reduced]:overflow-visible">
        <div
          id="wheel"
          data-wheel
          className="absolute top-(--cy) left-1/2 size-0 will-change-transform in-[.is-reduced]:static in-[.is-reduced]:mx-auto in-[.is-reduced]:grid in-[.is-reduced]:size-auto in-[.is-reduced]:max-w-(--max-w) in-[.is-reduced]:gap-4 in-[.is-reduced]:px-(--gutter)"
        >
          <div className={SPOKE_CLASS} style={{ "--a": "0deg" } as AngleStyle}>
            <div className={cn(RIM_ITEM_CLASS, "flex w-[min(88vw,860px)] flex-col items-center gap-3 text-center")}>
              <p className="m-0 font-serif text-[clamp(2rem,5.6vw,5rem)] leading-[1.12] font-bold tracking-[-0.02em] text-balance">
                {t("orbit.qTitle")}
              </p>
              <p className="m-0 text-[clamp(0.95rem,1.5vw,1.2rem)] text-muted-foreground">{t("orbit.qSub")}</p>
            </div>
          </div>

          {ORBIT_CARDS.map((card) => {
            const Icon = card.icon
            return (
              <div key={card.id} className={SPOKE_CLASS} style={{ "--a": card.angle } as AngleStyle}>
                <article
                  className={cn(
                    RIM_ITEM_CLASS,
                    "w-[clamp(220px,62vw,280px)] rounded-3xl border border-hairline p-6 shadow-tactile md:w-[clamp(236px,22vw,310px)]",
                    card.surfaceClass,
                  )}
                >
                  <Icon className="mb-3 size-11 text-foreground" weight="duotone" />
                  <h3 className="m-0 mb-1.5 font-serif text-[1.3rem] leading-tight font-bold">{t(card.titleKey)}</h3>
                  <p className="m-0 text-[14.5px] leading-relaxed text-muted-foreground">{t(card.descKey)}</p>
                </article>
              </div>
            )
          })}

          <div className={SPOKE_CLASS} style={{ "--a": "176deg" } as AngleStyle}>
            <div className={cn(RIM_ITEM_CLASS, "flex w-[min(88vw,860px)] flex-col items-center gap-3 text-center")}>
              <img src="/assets/logo/symbol-color.svg" alt="" width={84} height={84} />
              <p className="m-0 font-serif text-[clamp(2rem,5.6vw,5rem)] leading-[1.12] font-bold tracking-[-0.02em] text-balance">
                {t("orbit.endTitle")}
              </p>
              <p className="m-0 text-[clamp(0.95rem,1.5vw,1.2rem)] text-muted-foreground">{t("orbit.endSub")}</p>
            </div>
          </div>
        </div>
      </div>
    </section>
  )
}
