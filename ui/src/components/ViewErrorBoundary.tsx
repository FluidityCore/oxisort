import { Copy, RotateCcw, TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";
import { ErrorBoundary, type FallbackProps } from "react-error-boundary";
import { useTranslation } from "react-i18next";
import i18next from "i18next";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function detailOf(error: unknown): string {
  return error instanceof Error ? (error.stack ?? error.message) : String(error);
}

/** Tells the user right away, even when the broken view is off screen. */
function notify(error: unknown) {
  console.error(error);
  toast.error(i18next.t("app.crash.toast", { message: messageOf(error) }));
}

type ViewErrorBoundaryProps = {
  children: ReactNode;
  /** When any of these change, the view tries to draw again by itself. */
  resetKeys?: unknown[];
};

/**
 * Catches an error while drawing its children, so one broken view shows a message with a way
 * to retry instead of leaving the whole window blank.
 */
export function ViewErrorBoundary({ children, resetKeys }: ViewErrorBoundaryProps) {
  return (
    <ErrorBoundary FallbackComponent={ViewError} onError={notify} resetKeys={resetKeys}>
      {children}
    </ErrorBoundary>
  );
}

function ViewError({ error, resetErrorBoundary }: FallbackProps) {
  const { t } = useTranslation();
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(detailOf(error));
      toast.success(t("app.crash.copied"));
    } catch {
      toast.error(t("app.clipboard.failed"));
    }
  };
  return (
    <div
      role="alert"
      data-testid="view-error"
      className="flex flex-1 flex-col items-center justify-center gap-3 p-6 text-center"
    >
      <TriangleAlert className="size-8 text-destructive" aria-hidden="true" />
      <h2 className="text-lg font-semibold">{t("app.crash.title")}</h2>
      <p className="max-w-md text-sm text-muted-foreground">{t("app.crash.description")}</p>
      <code className="max-w-xl truncate rounded bg-muted px-2 py-1 text-xs">
        {messageOf(error)}
      </code>
      <div className="flex gap-2">
        <Button onClick={resetErrorBoundary}>
          <RotateCcw /> {t("app.crash.retry")}
        </Button>
        <Button variant="outline" onClick={() => void copy()}>
          <Copy /> {t("app.crash.copy")}
        </Button>
      </div>
    </div>
  );
}
