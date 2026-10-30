import { ImagePlus, ImageOff } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

export type CoverActions = {
  onSetCover: (key: string) => void;
  onClearCover: (key: string) => void;
};

export function InstanceCoverMenu({
  instanceKey,
  hasCover,
  onSetCover,
  onClearCover,
}: CoverActions & { instanceKey: string; hasCover: boolean }) {
  const { t } = useTranslation();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button variant="ghost" size="sm">
          <ImagePlus />
          {t("instances.cover.menu")}
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuItem onSelect={() => onSetCover(instanceKey)}>
          <ImagePlus />
          {t("instances.cover.change")}
        </DropdownMenuItem>
        {hasCover && (
          <DropdownMenuItem onSelect={() => onClearCover(instanceKey)}>
            <ImageOff />
            {t("instances.cover.remove")}
          </DropdownMenuItem>
        )}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
