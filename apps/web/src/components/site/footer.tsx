import { Link, useRouterState } from "@tanstack/react-router"
import type { MouseEvent } from "react"
import { useTranslation } from "react-i18next"

interface SiteFooterProps {
  onAnchorClick?: (hash: string) => void
}

export function SiteFooter({ onAnchorClick }: SiteFooterProps) {
  const { t } = useTranslation("common")
  const pathname = useRouterState({ select: (s) => s.location.pathname })
  const isHome = pathname === "/"

  const goHash = (hash: string) => (e: MouseEvent<HTMLAnchorElement>) => {
    if (isHome && onAnchorClick) {
      e.preventDefault()
      onAnchorClick(hash)
    }
  }

  return (
    <footer className="bg-background py-10">
      <div className="mise-container flex flex-wrap items-center justify-between gap-5">
        <Link
          to="/"
          aria-label={t("footer.backTopAria")}
          className="inline-flex items-center gap-2 py-1"
          onClick={() => {
            if (isHome && onAnchorClick) {
              onAnchorClick("#top")
            }
          }}
        >
          <img
            src="/assets/logo/lockup-horizontal-color.svg"
            alt="Mise"
            width={96}
            height={24}
            className="h-6 w-auto"
          />
        </Link>

        <div className="flex flex-wrap items-center gap-5 text-sm text-muted-foreground">
          <span>{t("footer.license")}</span>
          {isHome ? (
            <>
              <a
                href="#scaling"
                onClick={goHash("#scaling")}
                className="transition-colors hover:text-foreground hover:underline"
              >
                {t("nav.scaling")}
              </a>
              <a
                href="#cooking"
                onClick={goHash("#cooking")}
                className="transition-colors hover:text-foreground hover:underline"
              >
                {t("nav.cooking")}
              </a>
              <a
                href="#specs"
                onClick={goHash("#specs")}
                className="transition-colors hover:text-foreground hover:underline"
              >
                {t("nav.specs")}
              </a>
            </>
          ) : (
            <Link to="/" className="transition-colors hover:text-foreground hover:underline">
              {t("nav.backHome")}
            </Link>
          )}
          <Link to="/studio" className="transition-colors hover:text-foreground hover:underline">
            {t("nav.studio")}
          </Link>
        </div>
      </div>
    </footer>
  )
}
