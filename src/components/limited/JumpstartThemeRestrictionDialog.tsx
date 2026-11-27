import { useMemo, useState } from "react";
import { Check, Search } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogTitle } from "@/components/ui/dialog";
import { ManaSymbols } from "@/components/game/ManaSymbols";
import { jumpstartThemeKey } from "@/lib/jumpstart.utils";
import { cn } from "@/lib/utils";
import type { JumpstartThemeInfo } from "@/types/limited";

const COLORS = ["W", "U", "B", "R", "G"] as const;

interface JumpstartThemeRestrictionDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  themes: JumpstartThemeInfo[];
  showSetCode: boolean;
  allowedKeys: Set<string> | null;
  onApply: (nextAllowedKeys: Set<string> | null) => void;
}

export function JumpstartThemeRestrictionDialog({
  open,
  onOpenChange,
  themes,
  showSetCode,
  allowedKeys,
  onApply,
}: JumpstartThemeRestrictionDialogProps) {
  const allKeys = useMemo(() => themes.map(jumpstartThemeKey), [themes]);
  const [draft, setDraft] = useState<Set<string>>(() => new Set(allowedKeys ?? allKeys));
  const [search, setSearch] = useState("");
  const [colorFilter, setColorFilter] = useState<string | null>(null);

  const handleOpenChange = (nextOpen: boolean) => {
    if (nextOpen) {
      setDraft(new Set(allowedKeys ?? allKeys));
      setSearch("");
      setColorFilter(null);
    }
    onOpenChange(nextOpen);
  };

  const visibleThemes = useMemo(() => {
    const q = search.trim().toLowerCase();
    return themes.filter((t) => {
      if (colorFilter && !t.colors.includes(colorFilter)) return false;
      if (
        q &&
        !t.name.toLowerCase().includes(q) &&
        !(t.previewCard ?? "").toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [themes, search, colorFilter]);

  const toggleKey = (key: string) => {
    setDraft((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const selectVisible = () => {
    setDraft((prev) => {
      const next = new Set(prev);
      for (const t of visibleThemes) next.add(jumpstartThemeKey(t));
      return next;
    });
  };

  const deselectVisible = () => {
    setDraft((prev) => {
      const next = new Set(prev);
      for (const t of visibleThemes) next.delete(jumpstartThemeKey(t));
      return next;
    });
  };

  const selectOnlyColor = (color: string) => {
    setDraft(new Set(themes.filter((t) => t.colors.includes(color)).map(jumpstartThemeKey)));
  };

  const enabledCount = draft.size;
  const tooFew = enabledCount < 2;

  const handleApply = () => {
    if (tooFew) return;
    if (draft.size >= themes.length) {
      onApply(null);
    } else {
      onApply(new Set(draft));
    }
    onOpenChange(false);
  };

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent className="max-w-3xl h-[min(44rem,calc(var(--visual-viewport-height,100dvh)-2rem-var(--safe-area-inset-top)-var(--safe-area-inset-bottom)))] p-0 gap-0 overflow-hidden grid-rows-[auto_auto_minmax(0,1fr)_auto]">
        <div className="border-b px-6 py-4">
          <DialogTitle className="text-lg font-semibold">Restrict Jumpstart Themes</DialogTitle>
          <p className="mt-0.5 text-ui-body text-muted-foreground">
            Choose which themes can appear in your pack offers, random picks, and AI opponent decks.
          </p>
        </div>

        <div className="flex flex-col gap-2.5 border-b bg-muted/20 px-6 py-3">
          <div className="flex flex-wrap items-center gap-2">
            <div className="relative flex-1 min-w-[12rem]">
              <Search className="pointer-events-none absolute left-2.5 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
              <input
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Filter themes…"
                className="h-9 w-full rounded-md border border-input bg-background pl-8 pr-3 text-ui-input text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              />
            </div>
            <div className="flex items-center gap-1">
              {COLORS.map((c) => (
                <button
                  key={c}
                  type="button"
                  onClick={() => setColorFilter(colorFilter === c ? null : c)}
                  className={cn(
                    "h-8 w-8 rounded-md border text-ui-label font-semibold transition-colors",
                    colorFilter === c
                      ? "border-selection-border bg-selection text-selection-foreground"
                      : "border-border bg-card text-muted-foreground hover:text-foreground",
                  )}
                >
                  {c}
                </button>
              ))}
            </div>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2 text-ui-meta">
            <div className="flex flex-wrap items-center gap-1.5">
              <Button variant="outline" size="sm" onClick={selectVisible}>
                Select {search || colorFilter ? "shown" : "all"}
              </Button>
              <Button variant="outline" size="sm" onClick={deselectVisible}>
                Clear {search || colorFilter ? "shown" : "all"}
              </Button>
              <span className="ml-1 text-muted-foreground">Only:</span>
              {COLORS.map((c) => (
                <button
                  key={c}
                  type="button"
                  onClick={() => selectOnlyColor(c)}
                  className="rounded border border-border bg-card px-2 py-0.5 text-ui-caption font-semibold text-muted-foreground hover:border-foreground/30 hover:text-foreground"
                >
                  {c}
                </button>
              ))}
            </div>
            <span
              className={cn("font-medium", tooFew ? "text-destructive" : "text-muted-foreground")}
            >
              {enabledCount} / {themes.length} enabled
            </span>
          </div>
        </div>

        <div className="min-h-0 overflow-y-auto overscroll-contain px-6 py-3">
          <div className="grid auto-rows-max content-start grid-cols-1 gap-1.5 sm:grid-cols-2 md:grid-cols-3">
            {visibleThemes.map((theme) => {
              const key = jumpstartThemeKey(theme);
              const checked = draft.has(key);
              const manaCost = theme.colors.map((c) => `{${c}}`).join("");
              return (
                <button
                  key={key}
                  type="button"
                  onClick={() => toggleKey(key)}
                  className={cn(
                    "flex items-center justify-between gap-2 rounded-md border px-2.5 py-2 text-left transition-colors",
                    checked
                      ? "border-selection-border bg-selection text-selection-foreground"
                      : "border-border/70 bg-card/40 text-muted-foreground hover:border-foreground/30 hover:text-foreground",
                  )}
                >
                  <div className="flex min-w-0 items-center gap-2">
                    <span
                      className={cn(
                        "flex h-4 w-4 shrink-0 items-center justify-center rounded border",
                        checked
                          ? "border-selection-border bg-selection-border text-primary-foreground"
                          : "border-border bg-background",
                      )}
                    >
                      {checked && <Check className="h-3 w-3" aria-hidden="true" />}
                    </span>
                    <span className="truncate text-ui-label font-medium text-foreground">
                      {theme.name}
                    </span>
                  </div>
                  <div className="flex shrink-0 items-center gap-1">
                    {manaCost && <ManaSymbols cost={manaCost} size="sm" />}
                    {showSetCode && (
                      <span className="rounded bg-muted px-1 py-0.5 text-ui-caption font-medium text-foreground">
                        {theme.setCode}
                      </span>
                    )}
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 border-t bg-muted/10 px-6 py-3">
          <span className="text-ui-meta text-muted-foreground">
            {tooFew
              ? "Enable at least 2 themes to play Jumpstart."
              : draft.size >= themes.length
                ? "All themes enabled."
                : `Restricted to ${draft.size} themes.`}
          </span>
          <div className="flex items-center gap-2">
            <Button variant="ghost" size="sm" onClick={() => onOpenChange(false)}>
              Cancel
            </Button>
            <Button variant="primary" size="sm" disabled={tooFew} onClick={handleApply}>
              Apply
            </Button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
