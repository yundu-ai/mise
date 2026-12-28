import { Environment, Lightformer, OrbitControls, useGLTF } from "@react-three/drei"
import { Canvas, useFrame, useThree } from "@react-three/fiber"
import { cn } from "cn"
import { gsap } from "gsap"
import {
  Component,
  type ComponentRef,
  type ReactNode,
  Suspense,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from "react"
import * as THREE from "three"

import type { CameraPreset, MoodId } from "@/lib/schemas/recipe"
import { stageActions, stageRig, stageSelectors, useStageStore } from "@/stores/stage"

const DISH_MODELS: Record<MoodId, string> = {
  terracotta: "/assets/models/mise-xiaolongbao.glb",
  sage: "/assets/models/mise-dongpo.glb",
  charcoal: "/assets/models/mise-lionhead.glb",
}

const MOOD_LIGHTS: Record<MoodId, { key: number; ki: number; rim: number; ri: number; env: number }> = {
  terracotta: { key: 0xfff5e6, ki: 2.1, rim: 0xdf7655, ri: 0.9, env: 0.75 },
  sage: { key: 0xf4fff6, ki: 2.0, rim: 0x9fc2ac, ri: 0.95, env: 0.8 },
  charcoal: { key: 0xffd0ad, ki: 2.35, rim: 0xdf7655, ri: 1.4, env: 0.55 },
}

const VIEW_PRESETS: Record<CameraPreset, { polar: number; azimuth: number; zoom: number }> = {
  iso: { polar: 1.04, azimuth: 0.35, zoom: 1.0 },
  top: { polar: 0.22, azimuth: 0.15, zoom: 0.92 },
  front: { polar: 1.38, azimuth: 0.0, zoom: 0.96 },
}

const TARGET = new THREE.Vector3(0, 0.032, 0)

function computeBaseDist(fovDeg: number, aspect: number): number {
  const tanH = Math.tan(THREE.MathUtils.degToRad(fovDeg / 2))
  const distW = 0.44 / (2 * tanH * Math.max(aspect, 0.4) * 0.72)
  const distH = 0.3 / (2 * tanH * 0.48)
  return Math.max(distW, distH)
}

interface DishAssetProps {
  url: string
  visible: boolean
}

function DishAsset({ url, visible }: DishAssetProps) {
  const gltf = useGLTF(url)

  const normalized = useMemo(() => {
    const cloned = gltf.scene.clone(true)
    cloned.traverse((obj) => {
      if (obj instanceof THREE.Mesh && obj.material) {
        const materials = Array.isArray(obj.material) ? obj.material : [obj.material]
        for (const mat of materials) {
          if ("flatShading" in mat) {
            ;(mat as THREE.MeshStandardMaterial).flatShading = false
            mat.needsUpdate = true
          }
        }
      }
    })
    const box = new THREE.Box3().setFromObject(cloned)
    const center = box.getCenter(new THREE.Vector3())
    cloned.position.set(-center.x * 0.45, -box.min.y, -center.z * 0.45)
    return cloned
  }, [gltf.scene])

  return <primitive object={normalized} visible={visible} />
}

interface StageSceneProps {
  reducedMotion: boolean
}

function StageScene({ reducedMotion }: StageSceneProps) {
  const mood = useStageStore(stageSelectors.mood)
  const cameraPreset = useStageStore(stageSelectors.cameraPreset)
  const cameraRequestNonce = useStageStore(stageSelectors.cameraRequestNonce)
  const zoomFactor = useStageStore(stageSelectors.zoomFactor)
  const zoomRequestNonce = useStageStore(stageSelectors.zoomRequestNonce)
  const orbitHitElement = useStageStore(stageSelectors.orbitHitElement)

  const { camera, size } = useThree()
  const pivotRef = useRef<THREE.Group>(null)
  const keyLightRef = useRef<THREE.DirectionalLight>(null)
  const rimLightRef = useRef<THREE.DirectionalLight>(null)
  const controlsRef = useRef<ComponentRef<typeof OrbitControls>>(null)
  const initializedRef = useRef(false)
  const [autoRotateEnabled, setAutoRotateEnabled] = useState(!reducedMotion)

  const keyTargetColor = useMemo(() => new THREE.Color(), [])
  const rimTargetColor = useMemo(() => new THREE.Color(), [])
  const sphericalScratch = useMemo(() => new THREE.Spherical(), [])
  const offsetScratch = useMemo(() => new THREE.Vector3(), [])

  useEffect(() => {
    stageActions.setWebglReady(true)
    return () => {
      stageActions.setWebglReady(false)
    }
  }, [])

  useEffect(() => {
    if (!(camera instanceof THREE.PerspectiveCamera)) return
    const aspect = size.width / Math.max(size.height, 1)
    const baseDist = computeBaseDist(camera.fov, aspect)
    const preset = VIEW_PRESETS[useStageStore.getState().cameraPreset]
    const currentZoom = useStageStore.getState().zoomFactor

    if (!initializedRef.current) {
      initializedRef.current = true
      const dest = new THREE.Vector3()
        .setFromSpherical(new THREE.Spherical(baseDist * preset.zoom, preset.polar, preset.azimuth))
        .add(TARGET)
      camera.position.copy(dest)
      controlsRef.current?.update()
      return
    }

    offsetScratch.copy(camera.position).sub(TARGET)
    sphericalScratch.setFromVector3(offsetScratch)
    const dest = new THREE.Vector3()
      .setFromSpherical(new THREE.Spherical(baseDist * currentZoom, sphericalScratch.phi, sphericalScratch.theta))
      .add(TARGET)
    camera.position.copy(dest)
    controlsRef.current?.update()
  }, [camera, size.width, size.height, offsetScratch, sphericalScratch])

  useEffect(() => {
    if (cameraRequestNonce === 0) return
    if (!(camera instanceof THREE.PerspectiveCamera)) return
    const aspect = size.width / Math.max(size.height, 1)
    const baseDist = computeBaseDist(camera.fov, aspect)
    const preset = VIEW_PRESETS[cameraPreset]
    const dest = new THREE.Vector3()
      .setFromSpherical(new THREE.Spherical(baseDist * preset.zoom, preset.polar, preset.azimuth))
      .add(TARGET)

    if (reducedMotion) {
      camera.position.copy(dest)
      controlsRef.current?.update()
      return
    }

    const tween = gsap.to(camera.position, {
      x: dest.x,
      y: dest.y,
      z: dest.z,
      duration: 0.75,
      ease: "power3.out",
      overwrite: "auto",
      onUpdate: () => {
        controlsRef.current?.update()
      },
    })
    return () => {
      tween.kill()
    }
  }, [camera, cameraPreset, cameraRequestNonce, reducedMotion, size.width, size.height])

  useEffect(() => {
    if (zoomRequestNonce === 0) return
    if (!(camera instanceof THREE.PerspectiveCamera)) return
    const aspect = size.width / Math.max(size.height, 1)
    const baseDist = computeBaseDist(camera.fov, aspect)
    offsetScratch.copy(camera.position).sub(TARGET)
    sphericalScratch.setFromVector3(offsetScratch)
    const dest = new THREE.Vector3()
      .setFromSpherical(new THREE.Spherical(baseDist * zoomFactor, sphericalScratch.phi, sphericalScratch.theta))
      .add(TARGET)

    if (reducedMotion) {
      camera.position.copy(dest)
      controlsRef.current?.update()
      return
    }

    const tween = gsap.to(camera.position, {
      x: dest.x,
      y: dest.y,
      z: dest.z,
      duration: 0.5,
      ease: "power3.out",
      overwrite: "auto",
      onUpdate: () => {
        controlsRef.current?.update()
      },
    })
    return () => {
      tween.kill()
    }
  }, [camera, zoomFactor, zoomRequestNonce, reducedMotion, size.width, size.height, offsetScratch, sphericalScratch])

  useFrame((state) => {
    const light = MOOD_LIGHTS[stageRig.mood]

    if (keyLightRef.current) {
      keyLightRef.current.color.lerp(keyTargetColor.set(light.key), 0.08)
      keyLightRef.current.intensity += (light.ki - keyLightRef.current.intensity) * 0.08
    }
    if (rimLightRef.current) {
      rimLightRef.current.color.lerp(rimTargetColor.set(light.rim), 0.08)
      rimLightRef.current.intensity += (light.ri - rimLightRef.current.intensity) * 0.08
    }
    state.scene.environmentIntensity += (light.env - state.scene.environmentIntensity) * 0.08

    if (pivotRef.current) {
      pivotRef.current.rotation.order = "YXZ"
      pivotRef.current.rotation.y = stageRig.scrollYaw + stageRig.spin + stageRig.moodSpin + stageRig.entrySpin
      pivotRef.current.rotation.x = stageRig.scrollPitch
      pivotRef.current.scale.setScalar(stageRig.scale)
      pivotRef.current.position.x = stageRig.nudgeX
    }
  })

  return (
    <>
      <Environment resolution={256} frames={1}>
        <Lightformer
          form="rect"
          intensity={2.2}
          color="#fff8ee"
          position={[0, 4, 2]}
          rotation={[Math.PI / 2.6, 0, 0]}
          scale={[6, 6, 1]}
        />
        <Lightformer
          form="ring"
          intensity={1.3}
          color="#f4e6d4"
          position={[-4, 2, -2]}
          rotation={[0, Math.PI / 3, 0]}
          scale={5}
        />
        <Lightformer
          form="rect"
          intensity={1.1}
          color="#df7655"
          position={[4, 1.5, -3]}
          rotation={[0, -Math.PI / 2.5, 0]}
          scale={[5, 3, 1]}
        />
      </Environment>

      <hemisphereLight args={[0xfffaf2, 0x7b6a58, 0.9]} />
      <directionalLight ref={keyLightRef} color={0xfff5e6} intensity={2.1} position={[1.2, 1.9, 1.5]} />
      <directionalLight ref={rimLightRef} color={0xdf7655} intensity={0.9} position={[-1.3, 0.9, -1.0]} />
      <directionalLight color={0xdfe8e1} intensity={0.5} position={[-0.9, 0.6, 1.2]} />

      <group ref={pivotRef} rotation={[0, 0, 0]}>
        <DishAsset url={DISH_MODELS.terracotta} visible={mood === "terracotta"} />
        <DishAsset url={DISH_MODELS.sage} visible={mood === "sage"} />
        <DishAsset url={DISH_MODELS.charcoal} visible={mood === "charcoal"} />
      </group>

      <OrbitControls
        ref={controlsRef}
        domElement={orbitHitElement ?? undefined}
        target={[TARGET.x, TARGET.y, TARGET.z]}
        enableDamping
        dampingFactor={0.065}
        enableRotate
        rotateSpeed={0.85}
        enablePan={false}
        enableZoom={false}
        minPolarAngle={0.14}
        maxPolarAngle={Math.PI * 0.48}
        autoRotate={autoRotateEnabled}
        autoRotateSpeed={0.7}
        onStart={() => {
          setAutoRotateEnabled(false)
          stageActions.setDraggingOrbit(true)
        }}
        onEnd={() => {
          stageActions.setDraggingOrbit(false)
        }}
      />
    </>
  )
}

class StageErrorBoundary extends Component<{ children: ReactNode; fallback: ReactNode }, { hasError: boolean }> {
  state = { hasError: false }

  static getDerivedStateFromError(): { hasError: boolean } {
    return { hasError: true }
  }

  render() {
    if (this.state.hasError) {
      return this.props.fallback
    }
    return this.props.children
  }
}

interface DishStageProps {
  reducedMotion: boolean
}

const subscribeClient = () => () => {}

export function DishStage({ reducedMotion }: DishStageProps) {
  const webglReady = useStageStore(stageSelectors.webglReady)
  const clientMounted = useSyncExternalStore(
    subscribeClient,
    () => true,
    () => false,
  )

  useEffect(() => {
    useGLTF.preload(DISH_MODELS.terracotta)
    useGLTF.preload(DISH_MODELS.sage)
    useGLTF.preload(DISH_MODELS.charcoal)
  }, [])

  return (
    <div
      id="stage3d"
      data-webgl={webglReady ? "ready" : "pending"}
      className="pointer-events-none fixed inset-0 z-5 in-[.is-reduced]:absolute in-[.is-reduced]:h-screen [&_*]:pointer-events-none!"
      aria-hidden="true"
    >
      <div data-stage-in className="absolute inset-0 will-change-transform">
        <img
          className={cn(
            "absolute top-[56%] left-1/2 w-[min(64vw,560px)] -translate-x-1/2 -translate-y-1/2",
            webglReady && "hidden",
          )}
          src="/assets/renders/mise-xiaolongbao-iso.png"
          alt=""
        />
        {clientMounted && (
          <StageErrorBoundary fallback={null}>
            <Canvas
              id="hero-canvas"
              className="block size-full"
              dpr={[1, 2]}
              camera={{ fov: 33, near: 0.02, far: 10, position: [0.22, 0.34, 0.56] }}
              gl={{
                antialias: true,
                alpha: true,
                powerPreference: "high-performance",
                toneMapping: THREE.ACESFilmicToneMapping,
                toneMappingExposure: 1.08,
                outputColorSpace: THREE.SRGBColorSpace,
              }}
            >
              <Suspense fallback={null}>
                <StageScene reducedMotion={reducedMotion} />
              </Suspense>
            </Canvas>
          </StageErrorBoundary>
        )}
      </div>
    </div>
  )
}
