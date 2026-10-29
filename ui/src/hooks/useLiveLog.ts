import { Channel } from "@tauri-apps/api/core";
import { useEffect, useRef } from "react";
import { toast } from "sonner";

import { commands, type LogContent, type LogEvent } from "@/bindings";
import { describeError } from "@/lib/messages";

type LiveLog = {
  gameId: string;
  /** The log being followed, and what was read of it: the watch starts where that ends. */
  name: string | null;
  content: LogContent | null;
  /** Whether to follow it. */
  live: boolean;
  onAppend: (text: string) => void;
  /** The game started a new log: read it again. */
  onReset: () => void;
};

/**
 * Follows the log while `live`: the backend polls the file and sends only the
 * lines written since what was read. Stops when turned off, on another log, or on unmount.
 */
export function useLiveLog({ gameId, name, content, live, onAppend, onReset }: LiveLog) {
  // The latest callbacks, so the watch is not restarted every time they change.
  const handlers = useRef({ onAppend, onReset });
  useEffect(() => {
    handlers.current = { onAppend, onReset };
  });

  useEffect(() => {
    if (!live || name === null || content === null) return;
    const watchId = crypto.randomUUID();
    const channel = new Channel<LogEvent>();
    channel.onmessage = (event) => {
      if (event.kind === "Append") handlers.current.onAppend(event.text);
      else handlers.current.onReset();
    };
    void commands.watchLog(gameId, name, watchId, content.offset, channel).then((result) => {
      if (result.status === "error") toast.error(describeError(result.error));
    });
    return () => void commands.stopLogWatch(watchId);
  }, [gameId, name, content, live]);
}
