import { useEffect, useRef } from "react";
import { LoaderCircle } from "lucide-react";
import { useTranslation } from "react-i18next";

type ProcessLogProps = {
  lines: string[];
  /** Accessible name, and what is being started while there is no output yet. */
  program: string;
  testId: string;
};

/** The output of an external program, kept scrolled to the latest line. */
export function ProcessLog({ lines, program, testId }: ProcessLogProps) {
  const { t } = useTranslation();
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => {
    end.current?.scrollIntoView({ block: "end" });
  }, [lines.length]);
  return (
    <pre
      className="max-h-60 min-h-24 overflow-y-auto rounded-md border bg-muted/40 p-2 font-mono text-xs break-all whitespace-pre-wrap"
      data-testid={testId}
      aria-label={t("app.processLog.label", { program })}
    >
      {lines.length === 0 ? (
        <span className="flex items-center gap-2 text-muted-foreground">
          <LoaderCircle className="size-3 animate-spin" />{" "}
          {t("app.processLog.starting", { program })}
        </span>
      ) : (
        lines.join("\n")
      )}
      <div ref={end} />
    </pre>
  );
}
