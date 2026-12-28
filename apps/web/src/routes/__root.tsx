import { QueryClientProvider } from "@tanstack/react-query"
import { createRootRoute, HeadContent, Link, Outlet, Scripts } from "@tanstack/react-router"
import { useEffect } from "react"
import { I18nextProvider, useTranslation } from "react-i18next"

import { Button } from "@/components/ui/button"
import { Toaster } from "@/components/ui/toast"
import { TooltipProvider } from "@/components/ui/tooltip"
import { queryClient } from "@/lib/data/queries"
import { i18next } from "@/lib/i18n"
import { IllustrationSprite } from "@/pages/home/sprite"
import { PREFERENCES_STORAGE_KEY, usePreferencesStore } from "@/stores/preferences"
import prePaintBootstrapRaw from "@/utils/PrePaintBootstrap.js?raw"

import appCss from "@/styles/app.css?url"

const PRE_PAINT_BOOTSTRAP_SCRIPT = prePaintBootstrapRaw.replace("__PREFERENCES_STORAGE_KEY__", PREFERENCES_STORAGE_KEY)

function NotFoundView() {
  const { t } = useTranslation("common")
  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-4 bg-background px-6 text-center text-foreground">
      <img src="/assets/logo/symbol-color.svg" alt="Mise" width={56} height={56} />
      <h1 className="m-0 font-serif text-3xl font-bold">{t("notFound.code")}</h1>
      <p className="m-0 text-muted-foreground">{t("notFound.desc")}</p>
      <Button variant="tactile-primary" render={<Link to="/" />} nativeButton={false}>
        {t("notFound.back")}
      </Button>
    </div>
  )
}

function PreferencesSync() {
  useEffect(() => {
    void usePreferencesStore.persist.rehydrate()

    function onStorage(event: StorageEvent) {
      if (event.key === null || event.key === PREFERENCES_STORAGE_KEY) {
        void usePreferencesStore.persist.rehydrate()
      }
    }

    window.addEventListener("storage", onStorage)
    return () => window.removeEventListener("storage", onStorage)
  }, [])

  return null
}

export const Route = createRootRoute({
  head: () => ({
    meta: [
      { charSet: "utf-8" },
      { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" },
      { title: i18next.t("meta.title", { ns: "common" }) },
      {
        name: "description",
        content: i18next.t("meta.description", { ns: "common" }),
      },
      { name: "theme-color", content: "#F8F4EC" },
    ],
    links: [
      { rel: "icon", type: "image/svg+xml", href: "/assets/logo/favicon.svg" },
      { rel: "stylesheet", href: appCss },
    ],
    scripts: [
      {
        children: PRE_PAINT_BOOTSTRAP_SCRIPT,
      },
    ],
  }),
  component: RootDocument,
  notFoundComponent: NotFoundView,
})

function RootDocument() {
  return (
    <html lang="zh-CN" suppressHydrationWarning>
      <head>
        <HeadContent />
      </head>
      <body>
        <QueryClientProvider client={queryClient}>
          <I18nextProvider i18n={i18next}>
            <TooltipProvider>
              <Toaster>
                <PreferencesSync />
                <IllustrationSprite />
                <Outlet />
              </Toaster>
            </TooltipProvider>
          </I18nextProvider>
        </QueryClientProvider>
        <Scripts />
      </body>
    </html>
  )
}
