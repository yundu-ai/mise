import { useTranslation } from "react-i18next"

export function ManifestoSection() {
  const { t } = useTranslation("home")
  const bigWord = t("bigword.word")
  const chars = [...bigWord].map((ch, pos) => ({ id: `bw-${pos}`, ch }))

  return (
    <>
      <section
        data-bigword-section
        className="overflow-hidden border-b border-hairline bg-background pt-[clamp(60px,9vw,130px)] pb-[clamp(28px,4vw,56px)]"
        aria-label={t("bigword.aria")}
      >
        <div className="relative mise-container flex flex-col items-center gap-5 text-center">
          <div
            id="bigword"
            aria-label={bigWord}
            className="font-serif text-[clamp(3.6rem,17vw,16rem)] leading-none font-extrabold tracking-[-0.04em] whitespace-nowrap"
          >
            {chars.map((item) => (
              <span
                key={item.id}
                data-bigword-letter
                className="inline-block origin-[50%_70%] will-change-transform"
                aria-hidden="true"
              >
                {item.ch === " " ? "\u00A0" : item.ch}
              </span>
            ))}
          </div>

          <svg
            data-bigword-sparkle
            className="absolute -top-[4%] left-[4%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:#e0a93b]"
            viewBox="0 0 100 100"
            aria-hidden="true"
          >
            <use href="#i-spark" />
          </svg>
          <svg
            data-bigword-sparkle
            className="absolute top-[8%] right-[6%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:var(--primary)]"
            viewBox="0 0 100 100"
            aria-hidden="true"
          >
            <use href="#i-spark" />
          </svg>
          <svg
            data-bigword-sparkle
            className="absolute right-[22%] bottom-[18%] h-auto w-[clamp(26px,3.4vw,54px)] [--c1:var(--sage)]"
            viewBox="0 0 100 100"
            aria-hidden="true"
          >
            <use href="#i-spark" />
          </svg>

          <p className="m-0 text-[clamp(0.95rem,1.4vw,1.15rem)] leading-relaxed text-muted-foreground">
            {t("bigword.caption1")}
            <br />
            {t("bigword.caption2")}
          </p>
        </div>
      </section>

      <section
        className="border-b border-hairline bg-background py-[clamp(72px,9vw,132px)]"
        aria-label={t("manifesto.aria")}
      >
        <div className="mise-container">
          <p className="m-0 max-w-[24ch] font-serif text-[clamp(1.9rem,4.1vw,3.65rem)] leading-[1.38] tracking-[-0.015em]">
            {t("manifesto.p1")}
            <span className="whitespace-nowrap">
              <span className="mx-[0.16em] inline-flex -translate-y-[0.1em] items-center rounded-4xl border-[1.5px] border-hairline bg-card px-[0.55em] py-[0.24em] align-middle font-sans text-[0.42em] leading-none font-bold tracking-[0.02em] text-foreground">
                {t("manifesto.chip1")}
              </span>
              {t("manifesto.p2")}
            </span>
            <span className="mx-[0.16em] inline-flex -translate-y-[0.1em] items-center rounded-4xl border-[1.5px] border-hairline bg-sage px-[0.55em] py-[0.24em] align-middle font-sans text-[0.42em] leading-none font-bold tracking-[0.02em] text-sage-foreground">
              {t("manifesto.chip2")}
            </span>
            {t("manifesto.p3")}
            <span className="mx-[0.16em] inline-flex -translate-y-[0.1em] items-center rounded-4xl border-[1.5px] border-hairline bg-primary px-[0.55em] py-[0.24em] align-middle font-sans text-[0.42em] leading-none font-bold tracking-[0.02em] text-primary-foreground">
              {t("manifesto.chip3")}
            </span>
            {t("manifesto.p4")}
          </p>

          <p className="mt-6 mb-0 max-w-[56ch] text-base text-muted-foreground">{t("manifesto.sub")}</p>
        </div>
      </section>
    </>
  )
}
