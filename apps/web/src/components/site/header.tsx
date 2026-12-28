import { ListIcon, SparkleIcon, TranslateIcon } from "@phosphor-icons/react"
import { Link, useRouterState } from "@tanstack/react-router"
import { cn } from "cn"
import { gsap } from "gsap"
import { useEffect, useRef, useState } from "react"
import { useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import { Separator } from "@/components/ui/separator"
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger } from "@/components/ui/sheet"
import { preferencesActions } from "@/stores/preferences"
import { stageSelectors, useStageStore } from "@/stores/stage"

interface SiteHeaderProps {
  onAnchorClick?: (hash: string) => void
}

const ANCHOR_ITEMS = [
  { hash: "#scaling", navKey: "nav.scaling", mobileKey: "nav.mobileScaling" },
  { hash: "#shelf", navKey: "nav.shelf", mobileKey: "nav.mobileShelf" },
  { hash: "#cooking", navKey: "nav.cooking", mobileKey: "nav.mobileCooking" },
  { hash: "#approval", navKey: "nav.approval", mobileKey: "nav.mobileApproval" },
  { hash: "#specs", navKey: "nav.specs", mobileKey: "nav.mobileSpecs" },
] as const

export function SiteHeader({ onAnchorClick }: SiteHeaderProps) {
  const { t } = useTranslation("common")
  const mood = useStageStore(stageSelectors.mood)
  const pathname = useRouterState({ select: (s) => s.location.pathname })
  const isHome = pathname === "/"

  const headerRef = useRef<HTMLElement>(null)
  const [scrolledPast, setScrolledPast] = useState(false)
  const [sheetOpen, setSheetOpen] = useState(false)

  const isSolid = !isHome || scrolledPast
  const useDarkLockup = isHome && mood === "charcoal" && !isSolid

  useEffect(() => {
    if (!isHome) {
      if (headerRef.current) {
        gsap.set(headerRef.current, { y: 0 })
      }
      return
    }

    let lastY = window.scrollY
    let hidden = false
    const motionOn = document.documentElement.classList.contains("has-motion")

    const onScroll = () => {
      const y = window.scrollY
      setScrolledPast(y > 40)
      if (!motionOn || !headerRef.current) return

      const down = y > lastY + 2
      const up = y < lastY - 2
      if (down && y > 240 && !hidden && !sheetOpen) {
        hidden = true
        gsap.to(headerRef.current, {
          y: -110,
          duration: 0.3,
          ease: "power3.in",
          overwrite: "auto",
        })
      } else if ((up || y < 120) && hidden) {
        hidden = false
        gsap.to(headerRef.current, {
          y: 0,
          duration: 0.3,
          ease: "power3.out",
          overwrite: "auto",
        })
      }
      lastY = y
    }

    window.addEventListener("scroll", onScroll, { passive: true })
    return () => window.removeEventListener("scroll", onScroll)
  }, [isHome, sheetOpen])

  const handleAnchor = (hash: string) => {
    setSheetOpen(false)
    if (isHome && onAnchorClick) {
      onAnchorClick(hash)
    }
  }

  return (
    <header
      ref={headerRef}
      id="site-header"
      className={cn(
        "fixed inset-x-0 top-0 z-40 flex h-(--nav-h) items-center justify-between border-b px-(--gutter) transition-[background-color,border-color] duration-300",
        isSolid ? "border-foreground/14 bg-background/90 backdrop-blur-md" : "border-transparent bg-transparent",
      )}
    >
      <Link
        to="/"
        aria-label={t("nav.homeAria")}
        className="inline-flex items-center gap-2 py-1.5"
        onClick={() => {
          if (isHome && onAnchorClick) {
            onAnchorClick("#top")
          }
        }}
      >
        <img
          src={
            useDarkLockup ? "/assets/logo/lockup-horizontal-color-dark.svg" : "/assets/logo/lockup-horizontal-color.svg"
          }
          alt="Mise"
          width={112}
          height={28}
          className="h-7 w-auto"
        />
      </Link>

      <nav className="hidden items-center gap-2 lg:flex" aria-label={t("nav.mainAria")}>
        {isHome ? (
          ANCHOR_ITEMS.map((item) => (
            <Button
              key={item.hash}
              variant="nav"
              size="sm"
              render={
                <a
                  href={item.hash}
                  aria-label={t(item.navKey)}
                  onClick={(e) => {
                    e.preventDefault()
                    handleAnchor(item.hash)
                  }}
                />
              }
              nativeButton={false}
            >
              {t(item.navKey)}
            </Button>
          ))
        ) : (
          <Button variant="nav" size="sm" render={<Link to="/" />} nativeButton={false}>
            {t("nav.backHome")}
          </Button>
        )}

        <Button
          variant={pathname === "/studio" ? "nav-primary" : "nav"}
          size="sm"
          render={<Link to="/studio" />}
          nativeButton={false}
        >
          <SparkleIcon data-icon="inline-start" />
          {t("nav.studio")}
        </Button>

        {isHome && (
          <Button
            variant="nav-primary"
            size="sm"
            render={
              <a
                href="#start"
                aria-label={t("nav.start")}
                onClick={(e) => {
                  e.preventDefault()
                  handleAnchor("#start")
                }}
              />
            }
            nativeButton={false}
          >
            {t("nav.start")}
          </Button>
        )}

        <Button
          variant="nav"
          size="sm"
          onClick={() => preferencesActions.toggleLocale()}
          aria-label={t("nav.switchLang")}
        >
          <TranslateIcon data-icon="inline-start" />
          {t("nav.langShort")}
        </Button>
      </nav>

      <div className="flex items-center gap-2 lg:hidden">
        <Button
          variant="nav"
          size="sm"
          onClick={() => preferencesActions.toggleLocale()}
          aria-label={t("nav.switchLang")}
        >
          <TranslateIcon data-icon="inline-start" />
          {t("nav.langShort")}
        </Button>

        <Sheet open={sheetOpen} onOpenChange={setSheetOpen}>
          <SheetTrigger render={<Button variant="nav" size="icon-sm" aria-label={t("nav.openMenu")} />}>
            <ListIcon />
          </SheetTrigger>
          <SheetContent side="right" className="border-hairline bg-card">
            <SheetHeader>
              <SheetTitle className="font-serif text-xl">{t("nav.mobileTitle")}</SheetTitle>
              <SheetDescription>{t("nav.mobileDesc")}</SheetDescription>
            </SheetHeader>
            <Separator />
            <nav className="flex flex-col gap-2 p-6" aria-label={t("nav.mobileAria")}>
              {isHome ? (
                ANCHOR_ITEMS.map((item) => (
                  <Button
                    key={item.hash}
                    variant="ghost"
                    className="justify-start text-base"
                    render={
                      <a
                        href={item.hash}
                        aria-label={t(item.mobileKey)}
                        onClick={(e) => {
                          e.preventDefault()
                          handleAnchor(item.hash)
                        }}
                      />
                    }
                    nativeButton={false}
                  >
                    {t(item.mobileKey)}
                  </Button>
                ))
              ) : (
                <Button
                  variant="ghost"
                  className="justify-start text-base"
                  render={<Link to="/" onClick={() => setSheetOpen(false)} />}
                  nativeButton={false}
                >
                  {t("nav.backHome")}
                </Button>
              )}

              <Button
                variant="tactile"
                className="mt-2 justify-start"
                render={<Link to="/studio" onClick={() => setSheetOpen(false)} />}
                nativeButton={false}
              >
                <SparkleIcon data-icon="inline-start" />
                {t("nav.mobileStudio")}
              </Button>

              {isHome && (
                <Button
                  variant="tactile-primary"
                  className="mt-1 justify-start"
                  render={
                    <a
                      href="#start"
                      aria-label={t("nav.mobileStart")}
                      onClick={(e) => {
                        e.preventDefault()
                        handleAnchor("#start")
                      }}
                    />
                  }
                  nativeButton={false}
                >
                  {t("nav.mobileStart")}
                </Button>
              )}
            </nav>
          </SheetContent>
        </Sheet>
      </div>
    </header>
  )
}
