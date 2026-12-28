import { create } from "zustand"
import { createJSONStorage, persist } from "zustand/middleware"

import { i18next, type Locale, nextLocale, parseLocale } from "@/lib/i18n"

export const PREFERENCES_STORAGE_KEY = "mise-web-preferences"

export function applyLocaleToDom(locale: Locale): void {
  if (i18next.language !== locale) {
    void i18next.changeLanguage(locale)
  }
  if (typeof document !== "undefined") {
    document.documentElement.lang = locale
    const metaDesc = document.querySelector<HTMLMetaElement>('meta[name="description"]')
    if (metaDesc) {
      metaDesc.content = i18next.getFixedT(locale, "common")("meta.description")
    }
  }
}

export interface PreferencesState {
  locale: Locale
}

const safeStorage = createJSONStorage<PreferencesState>(() => {
  if (typeof window === "undefined") {
    return {
      getItem: () => null,
      setItem: () => {},
      removeItem: () => {},
    }
  }
  return window.localStorage
})

export const usePreferencesStore = create<PreferencesState>()(
  persist(
    () => ({
      locale: "zh-CN" as Locale,
    }),
    {
      name: PREFERENCES_STORAGE_KEY,
      storage: safeStorage,
      skipHydration: true,
      partialize: (state) => ({ locale: state.locale }),
      onRehydrateStorage: () => (state) => {
        if (!state) return
        const locale = parseLocale(state.locale)
        applyLocaleToDom(locale)
      },
    },
  ),
)

export const preferencesSelectors = {
  locale: (s: PreferencesState) => s.locale,
}

export const preferencesActions = {
  setLocale(raw: string): void {
    const locale = parseLocale(raw)
    usePreferencesStore.setState({ locale })
    applyLocaleToDom(locale)
  },
  toggleLocale(): void {
    const next = nextLocale(usePreferencesStore.getState().locale)
    usePreferencesStore.setState({ locale: next })
    applyLocaleToDom(next)
  },
}
