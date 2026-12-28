import { create } from "zustand"

import type { CameraPreset, MoodId } from "@/lib/schemas/recipe"

export const MOOD_ORDER: readonly MoodId[] = ["terracotta", "sage", "charcoal"] as const

export interface StageRig {
  scrollYaw: number
  scrollPitch: number
  scale: number
  spin: number
  moodSpin: number
  entrySpin: number
  nudgeX: number
  mood: MoodId
}

/**
 * Mutable 60fps rig shared between GSAP ScrollTrigger tweens and React Three Fiber's useFrame.
 * Kept outside Zustand state so scroll-scrubbed animation never triggers React re-renders.
 */
export const stageRig: StageRig = {
  scrollYaw: 0,
  scrollPitch: 0,
  scale: 1,
  spin: 0,
  moodSpin: 0,
  entrySpin: 0,
  nudgeX: 0,
  mood: "terracotta",
}

export interface StageState {
  mood: MoodId
  cameraPreset: CameraPreset
  cameraRequestNonce: number
  zoomFactor: number
  zoomRequestNonce: number
  webglReady: boolean
  introPlayed: boolean
  isDraggingOrbit: boolean
  orbitHitElement: HTMLDivElement | null
}

const initialState: StageState = {
  mood: "terracotta",
  cameraPreset: "iso",
  cameraRequestNonce: 0,
  zoomFactor: 1.0,
  zoomRequestNonce: 0,
  webglReady: false,
  introPlayed: false,
  isDraggingOrbit: false,
  orbitHitElement: null,
}

export const useStageStore = create<StageState>()(() => initialState)

export const stageSelectors = {
  mood: (s: StageState) => s.mood,
  cameraPreset: (s: StageState) => s.cameraPreset,
  cameraRequestNonce: (s: StageState) => s.cameraRequestNonce,
  zoomFactor: (s: StageState) => s.zoomFactor,
  zoomRequestNonce: (s: StageState) => s.zoomRequestNonce,
  webglReady: (s: StageState) => s.webglReady,
  introPlayed: (s: StageState) => s.introPlayed,
  isDraggingOrbit: (s: StageState) => s.isDraggingOrbit,
  orbitHitElement: (s: StageState) => s.orbitHitElement,
}

export const stageActions = {
  setMood(mood: MoodId): void {
    stageRig.mood = mood
    useStageStore.setState({ mood })
  },
  setCameraPreset(preset: CameraPreset): void {
    const presetZoom = preset === "top" ? 0.92 : preset === "front" ? 0.96 : 1.0
    useStageStore.setState((s) => ({
      cameraPreset: preset,
      zoomFactor: presetZoom,
      cameraRequestNonce: s.cameraRequestNonce + 1,
    }))
  },
  stepZoom(delta: number): void {
    useStageStore.setState((s) => ({
      zoomFactor: Math.max(0.68, Math.min(1.42, s.zoomFactor + delta)),
      zoomRequestNonce: s.zoomRequestNonce + 1,
    }))
  },
  setWebglReady(ready: boolean): void {
    useStageStore.setState({ webglReady: ready })
  },
  markIntroPlayed(): void {
    useStageStore.setState({ introPlayed: true })
  },
  setDraggingOrbit(isDraggingOrbit: boolean): void {
    useStageStore.setState({ isDraggingOrbit })
  },
  setOrbitHitElement(orbitHitElement: HTMLDivElement | null): void {
    useStageStore.setState({ orbitHitElement })
  },
  resetRig(): void {
    stageRig.scrollYaw = 0
    stageRig.scrollPitch = 0
    stageRig.scale = 1
    stageRig.spin = 0
    stageRig.moodSpin = 0
    stageRig.entrySpin = 0
    stageRig.nudgeX = 0
  },
}
