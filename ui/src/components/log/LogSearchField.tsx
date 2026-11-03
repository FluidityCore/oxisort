import { Search } from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { useLogView } from "@/hooks/useLogView";

type Props = Pick<ReturnType<typeof useLogView>, "filter" | "search" | "searchNavigation">;

export function LogSearchField({ filter, search, searchNavigation }: Props) {
  const { t } = useTranslation();
  return (
    <div className="relative min-w-0 flex-1">
      <Search className="pointer-events-none absolute top-2 left-2 size-4 text-muted-foreground" />
      <Input
        aria-label={t("log.search")}
        placeholder={t("log.search")}
        aria-invalid={search.invalid}
        aria-describedby={search.invalid ? "log-search-error" : undefined}
        className="pr-44 pl-8"
        value={filter.search}
        onChange={(event) => filter.setSearch(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          searchNavigation.step(event.shiftKey ? -1 : 1);
        }}
      />
      <SearchControls filter={filter} search={search} searchNavigation={searchNavigation} />
      {search.invalid && (
        <p
          id="log-search-error"
          role="alert"
          className="absolute top-full z-10 rounded bg-popover px-2 py-1 text-xs text-destructive shadow"
        >
          {t("log.invalidRegex")}
        </p>
      )}
    </div>
  );
}

function SearchControls({ filter, searchNavigation }: Props) {
  const { t } = useTranslation();
  return (
    <div className="absolute inset-y-0 right-1 flex items-center gap-1">
      {filter.search && (
        <span
          role="status"
          className="text-xs text-muted-foreground tabular-nums"
          title={t("log.matchKeys")}
        >
          {t("log.matchPosition", {
            current: searchNavigation.current,
            total: searchNavigation.total,
          })}
        </span>
      )}
      <SearchToggle
        label={t("log.caseSensitive")}
        checked={filter.caseSensitive}
        onClick={() => filter.setCaseSensitive(!filter.caseSensitive)}
      >
        Aa
      </SearchToggle>
      <SearchToggle
        label={t("log.regex")}
        checked={filter.regex}
        onClick={() => filter.setRegex(!filter.regex)}
      >
        .*
      </SearchToggle>
    </div>
  );
}

function SearchToggle({
  label,
  checked,
  onClick,
  children,
}: {
  label: string;
  checked: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          type="button"
          size="icon-sm"
          variant={checked ? "secondary" : "ghost"}
          aria-pressed={checked}
          aria-label={label}
          onClick={onClick}
        >
          {children}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  );
}
