import { create } from "zustand"

import type { CollectionKey, WorkbenchRecipeKey } from "@/lib/schemas/recipe"

export type BurnerId = "pot" | "oven"

export interface BurnerTimer {
  total: number
  remaining: number
  running: boolean
}

export interface KitchenState {
  activeRecipeKey: WorkbenchRecipeKey
  servings: number
  checkedIngredients: Record<string, boolean>
  openLogs: Record<CollectionKey, boolean>
  activeBurner: BurnerId
  timers: Record<BurnerId, BurnerTimer>
  stepIdx: number
}

const initialState: KitchenState = {
  activeRecipeKey: "lionhead",
  servings: 2,
  checkedIngredients: {},
  openLogs: {
    slow: false,
    quick: false,
    roast: false,
  },
  activeBurner: "pot",
  timers: {
    pot: { total: 15 * 60, remaining: 15 * 60, running: false },
    oven: { total: 8 * 60, remaining: 8 * 60, running: false },
  },
  stepIdx: 0,
}

export const useKitchenStore = create<KitchenState>()(() => initialState)

export const kitchenSelectors = {
  activeRecipeKey: (s: KitchenState) => s.activeRecipeKey,
  servings: (s: KitchenState) => s.servings,
  checkedIngredients: (s: KitchenState) => s.checkedIngredients,
  openLogs: (s: KitchenState) => s.openLogs,
  activeBurner: (s: KitchenState) => s.activeBurner,
  timers: (s: KitchenState) => s.timers,
  stepIdx: (s: KitchenState) => s.stepIdx,
}

export const kitchenActions = {
  selectRecipe(key: WorkbenchRecipeKey, baseServings = 2): void {
    useKitchenStore.setState({
      activeRecipeKey: key,
      servings: baseServings,
    })
  },
  stepServings(delta: number): void {
    useKitchenStore.setState((s) => ({
      servings: Math.max(1, Math.min(12, s.servings + delta)),
    }))
  },
  toggleIngredient(itemId: string): void {
    useKitchenStore.setState((s) => ({
      checkedIngredients: {
        ...s.checkedIngredients,
        [itemId]: !s.checkedIngredients[itemId],
      },
    }))
  },
  toggleCookLog(collection: CollectionKey): void {
    useKitchenStore.setState((s) => ({
      openLogs: {
        ...s.openLogs,
        [collection]: !s.openLogs[collection],
      },
    }))
  },
  selectBurner(burner: BurnerId): void {
    useKitchenStore.setState({ activeBurner: burner })
  },
  toggleActiveTimer(): void {
    useKitchenStore.setState((s) => {
      const current = s.timers[s.activeBurner]
      const nextRemaining = current.remaining === 0 ? current.total : current.remaining
      return {
        timers: {
          ...s.timers,
          [s.activeBurner]: {
            ...current,
            remaining: nextRemaining,
            running: !current.running,
          },
        },
      }
    })
  },
  resetActiveTimer(): void {
    useKitchenStore.setState((s) => {
      const current = s.timers[s.activeBurner]
      return {
        timers: {
          ...s.timers,
          [s.activeBurner]: {
            ...current,
            remaining: current.total,
            running: false,
          },
        },
      }
    })
  },
  tickTimers(): void {
    useKitchenStore.setState((s) => {
      let changed = false
      const nextTimers: Record<BurnerId, BurnerTimer> = { ...s.timers }
      for (const id of ["pot", "oven"] as const) {
        const timer = s.timers[id]
        if (timer.running && timer.remaining > 0) {
          const remaining = timer.remaining - 1
          nextTimers[id] = {
            ...timer,
            remaining,
            running: remaining > 0,
          }
          changed = true
        }
      }
      return changed ? { timers: nextTimers } : s
    })
  },
  stepCookingReader(delta: number, totalSteps: number): void {
    useKitchenStore.setState((s) => ({
      stepIdx: Math.max(0, Math.min(totalSteps - 1, s.stepIdx + delta)),
    }))
  },
  resetAll(): void {
    useKitchenStore.setState(initialState)
  },
}

export function formatMMSS(sec: number): string {
  const m = Math.floor(sec / 60)
  const s = sec % 60
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`
}
