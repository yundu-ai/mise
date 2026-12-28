import { ArrowCounterClockwiseIcon, ArrowUUpLeftIcon, CheckIcon, PencilSimpleLineIcon } from "@phosphor-icons/react"
import { useQuery } from "@tanstack/react-query"
import { useState } from "react"
import { useTranslation } from "react-i18next"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "@/components/ui/dialog"
import { toast } from "@/components/ui/toast"
import { draftsQueryOptions, useReviewDraftMutation } from "@/lib/data/queries"
import { type DraftStatus, pickText } from "@/lib/schemas/recipe"
import { DraftProposalForm } from "@/pages/studio/draft-form"
import { preferencesSelectors, usePreferencesStore } from "@/stores/preferences"

export function ApprovalSection() {
  const { t } = useTranslation("home")
  const { t: tCommon } = useTranslation("common")
  const locale = usePreferencesStore(preferencesSelectors.locale)
  const { data: drafts = [] } = useQuery(draftsQueryOptions)
  const reviewDraft = useReviewDraftMutation()
  const [dialogOpen, setDialogOpen] = useState(false)

  const activeDraft = drafts[0]

  const handleReview = async (status: DraftStatus) => {
    if (!activeDraft) return
    await reviewDraft.mutateAsync({ id: activeDraft.id, status })
    if (status === "approved") {
      toast.add({
        title: tCommon("draft.toastApprovedTitle"),
        description: tCommon("draft.toastApprovedDesc"),
        type: "success",
      })
    } else if (status === "rejected") {
      toast.add({
        title: tCommon("draft.toastRejectedTitle"),
        description: tCommon("draft.toastRejectedDesc"),
        type: "info",
      })
    }
  }

  const badgeVariant =
    activeDraft?.status === "approved" ? "sage" : activeDraft?.status === "rejected" ? "tactile-muted" : "terracotta"

  const statusText =
    activeDraft?.status === "approved"
      ? tCommon("draft.statusApproved")
      : activeDraft?.status === "rejected"
        ? tCommon("draft.statusRejected")
        : tCommon("draft.statusPending")

  return (
    <section
      id="approval"
      aria-labelledby="approval-title"
      className="border-b border-hairline bg-approval-band py-[clamp(60px,7.5vw,112px)]"
    >
      <div className="mise-container grid grid-cols-1 items-center gap-[clamp(28px,4.5vw,60px)] lg:grid-cols-[0.9fr_1.1fr]">
        <div className="flex flex-col gap-4">
          <h2 id="approval-title" className="m-0 type-section-title">
            {t("approval.title")}
          </h2>
          <p className="m-0 max-w-[46ch] text-base text-muted-foreground">{t("approval.desc")}</p>
          <div className="pt-2">
            <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
              <DialogTrigger render={<Button variant="tactile" size="lg" />}>
                <PencilSimpleLineIcon data-icon="inline-start" />
                {t("approval.proposeNew")}
              </DialogTrigger>
              <DialogContent className="border border-hairline bg-card shadow-tactile-lg sm:max-w-lg">
                <DialogHeader>
                  <DialogTitle className="font-serif text-xl">{t("approval.dialogTitle")}</DialogTitle>
                  <DialogDescription>{t("approval.dialogDesc")}</DialogDescription>
                </DialogHeader>
                <DraftProposalForm onSuccess={() => setDialogOpen(false)} onCancel={() => setDialogOpen(false)} />
              </DialogContent>
            </Dialog>
          </div>
        </div>

        {activeDraft && (
          <div
            id="draft-card"
            className="rounded-xl border border-hairline bg-card p-[clamp(22px,3vw,32px)] shadow-tactile-lg"
          >
            <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border pb-3.5">
              <div>
                <strong className="block text-base">
                  {t("approval.draftHeading", { title: pickText(activeDraft.title, locale) })}
                </strong>
                <div className="text-[13px] text-muted-foreground">
                  {t("approval.sourceMeta", { servings: activeDraft.servings })}
                </div>
              </div>
              <Badge variant={badgeVariant} className="h-7 px-3 text-[13px]">
                {statusText}
              </Badge>
            </div>

            <div className="my-5 flex flex-col gap-1.5 rounded-sm border border-dashed border-hairline bg-background p-4 text-sm leading-relaxed">
              <div>
                <span className="font-semibold">{t("approval.diffLabel")}</span>
                {pickText(activeDraft.proposedDiff, locale)}
              </div>
              <div>
                <span className="font-semibold">{t("approval.originLabel")}</span>
                {pickText(activeDraft.originPolicy, locale)}
              </div>
            </div>

            <div className="flex flex-wrap gap-2.5">
              {activeDraft.status === "pending" ? (
                <>
                  <Button
                    variant="tactile-sage"
                    size="lg"
                    disabled={reviewDraft.isPending}
                    onClick={() => void handleReview("approved")}
                  >
                    <CheckIcon data-icon="inline-start" weight="bold" />
                    {tCommon("draft.approve")}
                  </Button>
                  <Button
                    variant="tactile"
                    size="lg"
                    disabled={reviewDraft.isPending}
                    onClick={() => void handleReview("rejected")}
                  >
                    <ArrowUUpLeftIcon data-icon="inline-start" />
                    {tCommon("draft.reject")}
                  </Button>
                </>
              ) : (
                <Button
                  variant="tactile"
                  size="lg"
                  disabled={reviewDraft.isPending}
                  onClick={() => void handleReview("pending")}
                >
                  <ArrowCounterClockwiseIcon data-icon="inline-start" />
                  {tCommon("draft.resetDemo")}
                </Button>
              )}
            </div>
          </div>
        )}
      </div>
    </section>
  )
}
