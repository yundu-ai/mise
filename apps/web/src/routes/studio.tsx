import { createFileRoute, useNavigate } from "@tanstack/react-router"

import { draftsQueryOptions, queryClient, recipesQueryOptions } from "@/lib/data/queries"
import { i18next } from "@/lib/i18n"
import { type StudioSearch, StudioSearchSchema } from "@/lib/schemas/recipe"
import { StudioPage } from "@/pages/studio/page"

export const Route = createFileRoute("/studio")({
  head: () => ({
    meta: [{ title: i18next.t("meta.studioTitle", { ns: "common" }) }],
  }),
  validateSearch: StudioSearchSchema,
  loader: async () => {
    await Promise.all([
      queryClient.ensureQueryData(recipesQueryOptions),
      queryClient.ensureQueryData(draftsQueryOptions),
    ])
  },
  component: StudioRoute,
})

function StudioRoute() {
  const search = Route.useSearch()
  const navigate = useNavigate({ from: Route.fullPath })

  const handleUpdateSearch = (patch: Partial<StudioSearch>) => {
    void navigate({
      search: (prev) => ({
        ...prev,
        ...patch,
      }),
      replace: true,
    })
  }

  return <StudioPage search={search} onUpdateSearch={handleUpdateSearch} />
}
