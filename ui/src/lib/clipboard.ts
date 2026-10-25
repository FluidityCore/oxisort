import { toast } from "sonner";

/** Copies `text` to the clipboard and says what was copied. */
export async function copyText(text: string, what: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    toast.success(`Copied ${what} to the clipboard`);
  } catch {
    toast.error("Couldn't copy to the clipboard");
  }
}
