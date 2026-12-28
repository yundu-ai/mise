import { describe, expect, it } from "vitest"

import { i18next } from "@/lib/i18n"

import { preferencesActions, usePreferencesStore } from "./preferences"

describe("preferences store", () => {
  it("defaults to zh-CN and toggles cleanly between zh-CN and en-US", () => {
    preferencesActions.setLocale("zh-CN")
    expect(usePreferencesStore.getState().locale).toBe("zh-CN")
    expect(i18next.language).toBe("zh-CN")

    preferencesActions.toggleLocale()
    expect(usePreferencesStore.getState().locale).toBe("en-US")
    expect(i18next.language).toBe("en-US")

    preferencesActions.toggleLocale()
    expect(usePreferencesStore.getState().locale).toBe("zh-CN")
  })
})
