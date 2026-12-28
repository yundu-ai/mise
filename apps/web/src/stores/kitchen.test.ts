import { beforeEach, describe, expect, it } from "vitest"

import { formatMMSS, kitchenActions, useKitchenStore } from "./kitchen"

describe("kitchen store", () => {
  beforeEach(() => {
    kitchenActions.resetAll()
  })

  it("clamps servings between 1 and 12 and toggles ingredient checklist", () => {
    kitchenActions.stepServings(-10)
    expect(useKitchenStore.getState().servings).toBe(1)

    kitchenActions.stepServings(20)
    expect(useKitchenStore.getState().servings).toBe(12)

    kitchenActions.toggleIngredient("lionhead-pork")
    expect(useKitchenStore.getState().checkedIngredients["lionhead-pork"]).toBe(true)
    kitchenActions.toggleIngredient("lionhead-pork")
    expect(useKitchenStore.getState().checkedIngredients["lionhead-pork"]).toBe(false)
  })

  it("runs and resets multi-burner timers independently", () => {
    kitchenActions.toggleActiveTimer()
    kitchenActions.tickTimers()
    expect(useKitchenStore.getState().timers.pot.remaining).toBe(15 * 60 - 1)
    expect(useKitchenStore.getState().timers.oven.remaining).toBe(8 * 60)
    expect(formatMMSS(15 * 60 - 1)).toBe("14:59")

    kitchenActions.resetActiveTimer()
    expect(useKitchenStore.getState().timers.pot.remaining).toBe(15 * 60)
    expect(useKitchenStore.getState().timers.pot.running).toBe(false)
  })
})
