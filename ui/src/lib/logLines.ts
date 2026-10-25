export type LogLevel = "error" | "warning";

// Generic patterns shared by Unity and .NET logs; no game-specific wording.
const ERROR_PATTERN = /exception|error/i;
const WARNING_PATTERN = /warning/i;

/** How a log line should be highlighted, or `null` for an ordinary line. */
export function logLevel(line: string): LogLevel | null {
  if (ERROR_PATTERN.test(line)) return "error";
  if (WARNING_PATTERN.test(line)) return "warning";
  return null;
}

/** The lines of a log's text, without the empty one a final newline leaves. */
export function splitLog(text: string): string[] {
  const lines = text.split(/\r?\n/);
  if (lines[lines.length - 1] === "") lines.pop();
  return lines;
}

/** The lines to show: all of them, or only the errors. */
export function visibleLines(lines: string[], errorsOnly: boolean): string[] {
  return errorsOnly ? lines.filter((line) => logLevel(line) === "error") : lines;
}
