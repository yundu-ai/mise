import { createFileRoute } from "@tanstack/react-router"

import { draftsQueryOptions, queryClient, recipesQueryOptions } from "@/lib/data/queries"
import { HomePage } from "@/pages/home/page"

export const Route = createFileRoute("/")({
  loader: async () => {
    await Promise.all([
      queryClient.ensureQueryData(recipesQueryOptions),
      queryClient.ensureQueryData(draftsQueryOptions),
    ])
  },
  component: HomePage,
})
