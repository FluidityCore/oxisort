export function playedAgo(date: string, language: string, now = Date.now()): string {
  const seconds = Math.max(0, (now - Date.parse(date)) / 1_000);
  const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ["year", 31_536_000],
    ["month", 2_592_000],
    ["day", 86_400],
    ["hour", 3_600],
    ["minute", 60],
    ["second", 1],
  ];
  const [unit, size] = units.find(([, size]) => seconds >= size) ?? ["second", 1];
  return new Intl.RelativeTimeFormat(language, { numeric: "auto" }).format(
    -Math.floor(seconds / size),
    unit,
  );
}

export function playDuration(seconds: number, language: string): string {
  const hours = seconds >= 3_600;
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit: hours ? "hour" : "minute",
    unitDisplay: "short",
    maximumFractionDigits: hours ? 1 : 0,
  }).format(seconds / (hours ? 3_600 : 60));
}
