import { cn } from "cn"
import { useTranslation } from "react-i18next"

interface SpecItem {
  id: string
  title: string
  desc: string
  accent: boolean
}

export function SpecsSection() {
  const { t } = useTranslation("home")
  const items = t("specs.items", { returnObjects: true }) as SpecItem[]

  return (
    <section
      id="specs"
      aria-labelledby="specs-title"
      className="border-b border-hairline bg-background py-[clamp(56px,7vw,104px)]"
    >
      <div className="mise-container">
        <div className="mb-[clamp(28px,4vw,48px)] flex flex-wrap items-end justify-between gap-5">
          <h2 id="specs-title" className="m-0 type-section-title">
            {t("specs.title")}
          </h2>
          <p className="m-0 max-w-[46ch] text-base text-muted-foreground">{t("specs.desc")}</p>
        </div>

        <div className="grid grid-cols-1 border-t border-l border-hairline lg:grid-cols-2">
          {items.map((spec) => (
            <div
              key={spec.id}
              className={cn(
                "border-r border-b border-hairline p-[clamp(24px,3vw,36px)]",
                spec.accent ? "bg-muted" : "bg-card",
              )}
            >
              <h3 className="m-0 mb-2.5 font-serif text-[21px] font-bold">{spec.title}</h3>
              <p className="m-0 text-[15px] leading-[1.7] text-muted-foreground">{spec.desc}</p>
            </div>
          ))}
        </div>
      </div>
    </section>
  )
}
