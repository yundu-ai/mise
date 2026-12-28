import { defineConfig } from "cf/config"

const PROD_DOMAIN = "mise.ironside.rs"

export default defineConfig({
  worker: {
    name: "mise-ironside-rs",
    entrypoint: "@tanstack/react-start/server-entry",
    compatibilityDate: "2026-12-27",
    compatibilityFlags: ["nodejs_compat"],
    domains: [PROD_DOMAIN],
    workersDev: false,
    observability: {
      enabled: true,
      logs: {
        enabled: true,
        headSamplingRate: 1,
      },
      traces: {
        enabled: true,
        headSamplingRate: 0.05,
      },
    },
  },
})
