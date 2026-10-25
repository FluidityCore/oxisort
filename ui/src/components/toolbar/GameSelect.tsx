import { Check, ChevronDown } from "lucide-react";

import type { GameEntry } from "@/bindings";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

type GameSelectProps = {
  games: GameEntry[];
  gameId: string;
  onSelect: (gameId: string) => void;
};

/** Picks the game to manage. Hidden while there is nothing to choose between. */
export function GameSelect({ games, gameId, onSelect }: GameSelectProps) {
  if (games.length < 2) return null;
  const current = games.find((game) => game.id === gameId);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="outline" size="sm" aria-label="Game">
          {current?.name ?? gameId} <ChevronDown />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start">
        {games.map((game) => (
          <DropdownMenuItem key={game.id} onSelect={() => game.id !== gameId && onSelect(game.id)}>
            <Check className={game.id === gameId ? "" : "invisible"} />
            {game.name}
            {!game.detected && <span className="text-muted-foreground">(not found)</span>}
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
