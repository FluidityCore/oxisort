import { useTranslation } from "react-i18next";

import { nearestMark, type MinimapMark } from "@/lib/logNavigation";

const TONES = { error: "stroke-destructive", warning: "stroke-warning", accent: "stroke-primary" };
const LANES = { error: 2, warning: 6, accent: 10 };

type Props = { marks: MinimapMark[]; current: number | null; onJump: (id: number) => void };

export function LogMinimap({ marks, current, onJump }: Props) {
  const { t } = useTranslation();
  const selected = marks.find((mark) => mark.entryId === current);
  const handlers = minimapHandlers(marks, selected, onJump);
  return (
    <svg
      role="slider"
      aria-label={t("log.minimap")}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round((selected?.position ?? 0) * 100)}
      tabIndex={0}
      viewBox="0 0 12 1000"
      preserveAspectRatio="none"
      className="h-full w-4 shrink-0 cursor-pointer border-l bg-muted/30 focus-visible:ring-2 focus-visible:ring-ring"
      {...handlers}
    >
      <title>{t("log.minimap")}</title>
      <Marks marks={marks} />
      {selected && (
        <line
          x1={0}
          x2={12}
          y1={1 + selected.position * 998}
          y2={1 + selected.position * 998}
          strokeWidth={2}
          className="stroke-foreground"
        />
      )}
    </svg>
  );
}

function Marks({ marks }: { marks: MinimapMark[] }) {
  return (
    <>
      {marks.map((mark) => (
        <line
          key={`${mark.tone}:${mark.index}`}
          x1={LANES[mark.tone]}
          x2={LANES[mark.tone] + 2}
          y1={1 + mark.position * 998}
          y2={1 + mark.position * 998}
          strokeWidth={3}
          className={TONES[mark.tone]}
        />
      ))}
    </>
  );
}

function minimapHandlers(
  marks: MinimapMark[],
  selected: MinimapMark | undefined,
  onJump: (id: number) => void,
) {
  const onClick = (event: React.MouseEvent<SVGSVGElement>) => {
    const bounds = event.currentTarget.getBoundingClientRect();
    const mark = nearestMark(marks, (event.clientY - bounds.top) / bounds.height);
    if (mark) onJump(mark.entryId);
  };
  const onKeyDown = (event: React.KeyboardEvent<SVGSVGElement>) => {
    const index = selected ? marks.indexOf(selected) : -1;
    const keys: Record<string, MinimapMark | undefined> = {
      Home: marks[0],
      End: marks.at(-1),
      ArrowDown: marks[index + 1],
      ArrowUp: marks[Math.max(0, index - 1)],
    };
    const next = keys[event.key];
    if (!next) return;
    event.preventDefault();
    onJump(next.entryId);
  };
  return { onClick, onKeyDown };
}
