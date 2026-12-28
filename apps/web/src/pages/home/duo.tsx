import { useTranslation } from "react-i18next"

export function DuoBandSection() {
  const { t } = useTranslation("home")

  return (
    <section className="grid grid-cols-1 border-b border-hairline lg:grid-cols-2" aria-label={t("duo.aria")}>
      <div className="flex flex-col justify-between gap-7 border-b border-hairline bg-card px-[clamp(24px,4.5vw,64px)] py-[clamp(40px,5.5vw,84px)] lg:border-r lg:border-b-0">
        <div className="flex flex-col gap-5">
          <h2 className="m-0 type-duo-heading">{t("duo.leftTitle")}</h2>
          <p className="m-0 max-w-[48ch] text-base leading-[1.75] text-muted-foreground">{t("duo.leftBody")}</p>
        </div>
        <div className="grid grid-cols-2 border-t border-hairline">
          <div className="pt-4 pr-3.5 pb-1">
            <strong className="block font-serif text-[22px] text-foreground">{t("duo.leftFact1Val")}</strong>
            <span className="text-sm text-muted-foreground">{t("duo.leftFact1Label")}</span>
          </div>
          <div className="pt-4 pr-3.5 pb-1">
            <strong className="block font-serif text-[22px] text-foreground">{t("duo.leftFact2Val")}</strong>
            <span className="text-sm text-muted-foreground">{t("duo.leftFact2Label")}</span>
          </div>
        </div>
      </div>

      <div className="flex flex-col justify-between gap-7 bg-muted px-[clamp(24px,4.5vw,64px)] py-[clamp(40px,5.5vw,84px)]">
        <div className="flex flex-col gap-5">
          <h2 className="m-0 type-duo-heading">{t("duo.rightTitle")}</h2>
          <p className="m-0 max-w-[48ch] text-base leading-[1.75] text-muted-foreground">{t("duo.rightBody")}</p>
        </div>
        <div className="grid grid-cols-2 border-t border-hairline">
          <div className="pt-4 pr-3.5 pb-1">
            <strong className="block font-serif text-[22px] text-foreground">{t("duo.rightFact1Val")}</strong>
            <span className="text-sm text-muted-foreground">{t("duo.rightFact1Label")}</span>
          </div>
          <div className="pt-4 pr-3.5 pb-1">
            <strong className="block font-serif text-[22px] text-foreground">{t("duo.rightFact2Val")}</strong>
            <span className="text-sm text-muted-foreground">{t("duo.rightFact2Label")}</span>
          </div>
        </div>
      </div>
    </section>
  )
}
