import { defineConfig } from "cf/config";

const PROD_DOMAIN = "mise.ironside.rs";

export default defineConfig({
  worker: {
    name: "mise-ironside-rs",
    compatibilityDate: "2026-12-27",
    domains: [PROD_DOMAIN],
    workersDev: false,
    assets: {
      htmlHandling: "auto-trailing-slash",
      notFoundHandling: "none",
    },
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
});
