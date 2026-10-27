import { Button } from "@/components/ui/button";

type FilterToggleProps = {
  on: boolean;
  onClick: () => void;
  title?: string;
  children: React.ReactNode;
};

/** A small button that stays pressed while its filter is on. */
export function FilterToggle({ on, onClick, title, children }: FilterToggleProps) {
  return (
    <Button
      variant={on ? "secondary" : "ghost"}
      size="xs"
      title={title}
      aria-pressed={on}
      onClick={onClick}
    >
      {children}
    </Button>
  );
}
