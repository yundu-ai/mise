import { createInstance } from "i18next"
import { initReactI18next } from "react-i18next"

import enCommon from "@/locales/en-US/common.json"
import enHome from "@/locales/en-US/home.json"
import enRecipes from "@/locales/en-US/recipes.json"
import enStudio from "@/locales/en-US/studio.json"
import zhCommon from "@/locales/zh-CN/common.json"
import zhHome from "@/locales/zh-CN/home.json"
import zhRecipes from "@/locales/zh-CN/recipes.json"
import zhStudio from "@/locales/zh-CN/studio.json"

export type Locale = "zh-CN" | "en-US"

export const resources = {
  "zh-CN": {
    common: zhCommon,
    home: zhHome,
    studio: zhStudio,
    recipes: zhRecipes,
  },
  "en-US": {
    common: enCommon,
    home: enHome,
    studio: enStudio,
    recipes: enRecipes,
  },
} as const

export function parseLocale(raw: string | null | undefined): Locale {
  if (!raw) return "zh-CN"
  const normalized = raw.trim().toLowerCase()
  if (normalized === "en" || normalized === "en-us" || normalized.startsWith("en-")) {
    return "en-US"
  }
  return "zh-CN"
}

export function nextLocale(current: Locale): Locale {
  return current === "zh-CN" ? "en-US" : "zh-CN"
}

const i18next = createInstance()

void i18next.use(initReactI18next).init({
  resources,
  lng: "zh-CN",
  fallbackLng: "zh-CN",
  ns: ["common", "home", "studio", "recipes"],
  defaultNS: "common",
  initAsync: false,
  returnNull: false,
  interpolation: {
    escapeValue: false,
  },
  react: {
    useSuspense: false,
  },
})

declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: "common"
    resources: (typeof resources)["zh-CN"]
  }
}

export { i18next }
