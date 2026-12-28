import { describe, expect, it } from "vitest"

import { i18next, nextLocale, parseLocale, resources } from "./index"

function collectShape(value: unknown, prefix = ""): string[] {
  if (Array.isArray(value)) {
    const entries = [`${prefix}#len=${value.length}`]
    value.forEach((item, idx) => {
      entries.push(...collectShape(item, `${prefix}[${idx}]`))
    })
    return entries
  }
  if (value && typeof value === "object") {
    return Object.keys(value)
      .toSorted()
      .flatMap((key) => {
        const nextPrefix = prefix ? `${prefix}.${key}` : key
        return collectShape((value as Record<string, unknown>)[key], nextPrefix)
      })
  }
  return [`${prefix}:${typeof value}`]
}

const BANNED_JARGON = [
  "SQLite",
  "WebView",
  "HLC-LWW",
  "SHA-256",
  "WinitHost",
  "staticlib",
  "C-ABI",
  "Metal GPU",
  "AppKit",
  "UIKit",
  "TanStack",
  "Zod",
  "cargo run",
  "Rust 1.85",
  "mise-core",
  "mise-kernel",
  "CookLog",
  "RecipeOrigin",
  "RecipeDraft",
  "Copy-on-Write",
  "Local-First",
  "StarterPack",
  "MCP 2026",
]

describe("i18next JSON namespaces", () => {
  it("normalizes locale strings safely into zh-CN and en-US", () => {
    expect(parseLocale("zh-CN")).toBe("zh-CN")
    expect(parseLocale("zh")).toBe("zh-CN")
    expect(parseLocale("en")).toBe("en-US")
    expect(parseLocale("en-US")).toBe("en-US")
    expect(parseLocale("en-GB")).toBe("en-US")
    expect(parseLocale(null)).toBe("zh-CN")
    expect(parseLocale(undefined)).toBe("zh-CN")
  })

  it("toggles cleanly between zh-CN and en-US", () => {
    expect(nextLocale("zh-CN")).toBe("en-US")
    expect(nextLocale("en-US")).toBe("zh-CN")
  })

  it("keeps identical nested key shapes across zh-CN and en-US JSON namespaces", () => {
    expect(collectShape(resources["zh-CN"].common)).toEqual(collectShape(resources["en-US"].common))
    expect(collectShape(resources["zh-CN"].home)).toEqual(collectShape(resources["en-US"].home))
    expect(collectShape(resources["zh-CN"].studio)).toEqual(collectShape(resources["en-US"].studio))
    expect(collectShape(resources["zh-CN"].recipes)).toEqual(collectShape(resources["en-US"].recipes))
  })

  it("keeps all user-facing copy free of engineering and developer jargon", () => {
    for (const bundle of [resources["zh-CN"], resources["en-US"]]) {
      const serialized = JSON.stringify(bundle)
      for (const term of BANNED_JARGON) {
        expect(serialized).not.toContain(term)
      }
    }
  })

  it("interpolates placeholders across namespaces in both languages", () => {
    const tCommonZh = i18next.getFixedT("zh-CN", "common")
    const tCommonEn = i18next.getFixedT("en-US", "common")
    const tHomeZh = i18next.getFixedT("zh-CN", "home")
    const tHomeEn = i18next.getFixedT("en-US", "home")
    const tStudioZh = i18next.getFixedT("zh-CN", "studio")
    const tStudioEn = i18next.getFixedT("en-US", "studio")

    expect(tCommonZh("units.servings", { count: 4 })).toBe("4 人份")
    expect(tCommonEn("units.servings", { count: 4 })).toBe("4 servings")
    expect(tHomeZh("cooking.stepCounter", { current: 2, total: 4 })).toBe("第 2 步 / 共 4 步")
    expect(tHomeEn("cooking.stepCounter", { current: 2, total: 4 })).toBe("Step 2 of 4")
    expect(tStudioZh("ingredientPair", { scaled: 5, fixed: 4 })).toBe("5 项主料 · 4 项调味")
    expect(tStudioEn("ingredientPair", { scaled: 5, fixed: 4 })).toBe("5 measured · 4 to taste")
  })
})
