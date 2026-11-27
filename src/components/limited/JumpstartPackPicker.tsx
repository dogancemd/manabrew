import { useCallback, useEffect, useMemo, useState } from "react";
import { Loader2, RefreshCw, Search, Shuffle, SlidersHorizontal, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { AppSelect, AppSelectOption } from "@/components/ui/AppSelect";
import { JumpstartThemeCard } from "@/components/limited/JumpstartThemeCard";
import { JumpstartThemeRestrictionDialog } from "@/components/limited/JumpstartThemeRestrictionDialog";
import { useLimitedStore } from "@/stores/useLimitedStore";
import { ALL_JUMPSTART_SET_CODE, jumpstartThemeKey } from "@/lib/jumpstart.utils";
import { cn } from "@/lib/utils";
import type { JumpstartPackSelection, JumpstartThemeInfo } from "@/types/limited";

export type JumpstartPickMode = "classic" | "choose";

interface JumpstartPackPickerProps {
  initialSetCode?: string;
  initialPickMode?: JumpstartPickMode;
  busy?: boolean;
  busyLabel?: string;
  compact?: boolean;
  onComplete: (result: {
    setCode: string;
    selections: JumpstartPackSelection[];
    allowedThemes?: string[];
  }) => void;
}

const COLOR_FILTERS = ["W", "U", "B", "R", "G"] as const;

export function JumpstartPackPicker({
  initialSetCode,
  initialPickMode = "classic",
  busy = false,
  busyLabel = "Opening packs…",
  compact = false,
  onComplete,
}: JumpstartPackPickerProps) {
  const jumpstartSets = useLimitedStore((s) => s.jumpstartSets);
  const fetchJumpstartSets = useLimitedStore((s) => s.fetchJumpstartSets);
  const rollJumpstartOffers = useLimitedStore((s) => s.rollJumpstartOffers);

  const [loadingSets, setLoadingSets] = useState(jumpstartSets.length === 0);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [setCode, setSetCode] = useState<string>(initialSetCode ?? "");
  const [pickMode, setPickMode] = useState<JumpstartPickMode>(initialPickMode);
  const [firstPack, setFirstPack] = useState<JumpstartThemeInfo | null>(null);
  const [randomPacks, setRandomPacks] = useState<[JumpstartThemeInfo, JumpstartThemeInfo] | null>(
    null,
  );
  const [offers, setOffers] = useState<JumpstartThemeInfo[]>([]);
  const [rolling, setRolling] = useState(false);
  const [search, setSearch] = useState("");
  const [colorFilter, setColorFilter] = useState<string | null>(null);
  const [allowedKeys, setAllowedKeys] = useState<Set<string> | null>(null);
  const [restrictDialogOpen, setRestrictDialogOpen] = useState(false);

  const allowedThemesList = useMemo(
    () => (allowedKeys ? Array.from(allowedKeys) : undefined),
    [allowedKeys],
  );

  useEffect(() => {
    if (jumpstartSets.length > 0) {
      setLoadingSets(false);
      if (!setCode) {
        const preferred =
          jumpstartSets.find((s) => s.code === "J25") ??
          jumpstartSets.find((s) => s.code === "J22") ??
          jumpstartSets[0];
        if (preferred) setSetCode(preferred.code);
      }
      return;
    }
    let active = true;
    setLoadingSets(true);
    void fetchJumpstartSets()
      .then((sets) => {
        if (!active) return;
        setLoadingSets(false);
        if (!setCode && sets.length > 0) {
          const preferred =
            sets.find((s) => s.code === "J25") ?? sets.find((s) => s.code === "J22") ?? sets[0];
          setSetCode(preferred.code);
        }
      })
      .catch((err) => {
        if (!active) return;
        setLoadingSets(false);
        setLoadError(err instanceof Error ? err.message : String(err));
      });
    return () => {
      active = false;
    };
  }, [jumpstartSets, fetchJumpstartSets, setCode]);

  const rollOffers = useCallback(
    async (code: string, exclude: string[], allowed?: string[]) => {
      if (!code) return;
      setRolling(true);
      setLoadError(null);
      try {
        const next = await rollJumpstartOffers({
          setCode: code,
          excludeThemes: exclude,
          ...(allowed ? { allowedThemes: allowed } : {}),
          count: 3,
        });
        setOffers(next);
      } catch (err) {
        setLoadError(err instanceof Error ? err.message : String(err));
      } finally {
        setRolling(false);
      }
    },
    [rollJumpstartOffers],
  );

  useEffect(() => {
    if (pickMode !== "classic" || !setCode) return;
    void rollOffers(setCode, firstPack ? [firstPack.name] : [], allowedThemesList);
  }, [pickMode, setCode, firstPack, allowedThemesList, rollOffers]);

  const allThemesForSet = useMemo(() => {
    if (!setCode) return [];
    if (setCode === ALL_JUMPSTART_SET_CODE) {
      return jumpstartSets.flatMap((s) => s.themes);
    }
    return jumpstartSets.find((s) => s.code === setCode)?.themes ?? [];
  }, [jumpstartSets, setCode]);

  const filteredThemes = useMemo(() => {
    const q = search.trim().toLowerCase();
    return allThemesForSet.filter((t) => {
      if (allowedKeys && !allowedKeys.has(jumpstartThemeKey(t))) return false;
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
  }, [allThemesForSet, allowedKeys, search, colorFilter]);

  const handleSetChange = (nextCode: string) => {
    setRandomPacks(null);
    setSetCode(nextCode);
    setFirstPack(null);
    setAllowedKeys(null);
  };

  const handleApplyRestrictions = (nextKeys: Set<string> | null) => {
    setRandomPacks(null);
    setAllowedKeys(nextKeys);
    if (firstPack && nextKeys && !nextKeys.has(jumpstartThemeKey(firstPack))) {
      setFirstPack(null);
    }
  };

  const handleThemeSelect = (theme: JumpstartThemeInfo) => {
    if (busy || rolling) return;
    if (!firstPack) {
      setFirstPack(theme);
      return;
    }
    if (
      firstPack.name === theme.name &&
      firstPack.setCode === theme.setCode &&
      pickMode === "choose"
    ) {
      setFirstPack(null);
      return;
    }
    onComplete({
      setCode,
      selections: [
        { setCode: firstPack.setCode, themeName: firstPack.name },
        { setCode: theme.setCode, themeName: theme.name },
      ],
      allowedThemes: allowedThemesList,
    });
  };

  const handleRandomizeBoth = async () => {
    if (busy || rolling || !setCode) return;
    setRolling(true);
    setLoadError(null);
    try {
      const [first, second] = await rollJumpstartOffers({
        setCode,
        ...(allowedThemesList ? { allowedThemes: allowedThemesList } : {}),
        count: 2,
      });
      if (first && second) setRandomPacks([first, second]);
    } catch (err) {
      setLoadError(err instanceof Error ? err.message : String(err));
    } finally {
      setRolling(false);
    }
  };

  if (loadingSets) {
    return (
      <div className="flex items-center justify-center gap-2 py-12 text-muted-foreground">
        <Loader2 className="h-4 w-4 animate-spin" />
        <span>Loading Jumpstart packs…</span>
      </div>
    );
  }

  if (jumpstartSets.length === 0) {
    return (
      <div className="rounded-lg border border-border bg-muted/30 p-6 text-center text-ui-body text-muted-foreground">
        {loadError ?? "No Jumpstart sets are available in this build."}
      </div>
    );
  }

  const showSetBadges = setCode === ALL_JUMPSTART_SET_CODE;

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-4">
      <div className="flex flex-wrap items-center gap-2">
        <div className="min-w-[13rem] flex-1 sm:flex-initial">
          <AppSelect
            aria-label="Jumpstart set"
            value={setCode}
            onValueChange={handleSetChange}
            disabled={busy || rolling}
          >
            <AppSelectOption value={ALL_JUMPSTART_SET_CODE}>All Jumpstart Sets</AppSelectOption>
            {jumpstartSets.map((s) => (
              <AppSelectOption key={s.code} value={s.code}>
                {s.name} ({s.themes.length} themes)
              </AppSelectOption>
            ))}
          </AppSelect>
        </div>

        <div className="inline-flex rounded-md border border-border bg-muted/30 p-0.5">
          <button
            type="button"
            disabled={busy || rolling}
            onClick={() => {
              setRandomPacks(null);
              setPickMode("classic");
            }}
            className={cn(
              "rounded px-3 py-1.5 text-ui-label font-medium transition-colors",
              pickMode === "classic"
                ? "bg-selection text-selection-foreground"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            Pick 1 of 3
          </button>
          <button
            type="button"
            disabled={busy || rolling}
            onClick={() => {
              setRandomPacks(null);
              setPickMode("choose");
            }}
            className={cn(
              "rounded px-3 py-1.5 text-ui-label font-medium transition-colors",
              pickMode === "choose"
                ? "bg-selection text-selection-foreground"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            Choose any 2
          </button>
        </div>

        <Button
          variant={allowedKeys ? "selected" : "outline"}
          size="sm"
          disabled={busy || rolling}
          onClick={() => setRestrictDialogOpen(true)}
          className="gap-1.5"
        >
          <SlidersHorizontal className="h-4 w-4" />
          {allowedKeys
            ? `Themes (${allowedKeys.size}/${allThemesForSet.length})`
            : "Restrict themes"}
        </Button>

        <Button
          variant="outline"
          size="sm"
          disabled={busy || rolling}
          onClick={() => void handleRandomizeBoth()}
          className="ml-auto gap-1.5"
        >
          <Shuffle className="h-4 w-4" />
          Randomize both
        </Button>
      </div>

      {!randomPacks && (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border/70 bg-muted/20 px-3 py-2">
          <div className="flex flex-wrap items-center gap-2 text-ui-label">
            <span className="font-semibold text-foreground">
              {firstPack
                ? "Step 2 of 2: Pick your second pack"
                : "Step 1 of 2: Pick your first pack"}
            </span>
            {firstPack && (
              <span className="inline-flex items-center gap-1 rounded-full border border-selection-border bg-selection px-2.5 py-0.5 text-ui-meta font-medium text-selection-foreground">
                Pack 1: {firstPack.name}
                <button
                  type="button"
                  aria-label="Clear first pack"
                  disabled={busy}
                  onClick={() => setFirstPack(null)}
                  className="ml-0.5 rounded-full p-0.5 hover:bg-muted/50"
                >
                  <X className="h-3 w-3" />
                </button>
              </span>
            )}
          </div>
          {pickMode === "classic" && (
            <Button
              variant="ghost"
              size="sm"
              disabled={busy || rolling}
              onClick={() =>
                void rollOffers(setCode, firstPack ? [firstPack.name] : [], allowedThemesList)
              }
              className="gap-1.5"
            >
              <RefreshCw className={cn("h-3.5 w-3.5", rolling && "animate-spin")} />
              Reroll
            </Button>
          )}
        </div>
      )}

      {loadError && (
        <p className="text-ui-meta text-destructive" role="alert">
          {loadError}
        </p>
      )}

      {busy ? (
        <div className="flex flex-1 flex-col items-center justify-center gap-3 py-12 text-muted-foreground">
          <Loader2 className="h-6 w-6 animate-spin text-primary" />
          <p className="text-ui-body font-medium text-foreground">{busyLabel}</p>
        </div>
      ) : randomPacks ? (
        <div className="flex min-h-0 flex-1 flex-col gap-3">
          <h3 className="text-ui-label font-semibold">Your Jumpstart packs</h3>
          <div className="min-h-0 overflow-y-auto pr-1" aria-live="polite">
            <div className="grid auto-rows-max content-start grid-cols-1 gap-3 pb-2 sm:grid-cols-2">
              {randomPacks.map((pack) => (
                <JumpstartThemeCard
                  key={jumpstartThemeKey(pack)}
                  theme={pack}
                  showSetCode={showSetBadges}
                />
              ))}
            </div>
          </div>
          <Button
            variant="primary"
            className="self-start"
            disabled={rolling}
            onClick={() =>
              onComplete({
                setCode,
                selections: randomPacks.map((pack) => ({
                  setCode: pack.setCode,
                  themeName: pack.name,
                })),
                allowedThemes: allowedThemesList,
              })
            }
          >
            Use these packs
          </Button>
        </div>
      ) : pickMode === "classic" ? (
        <div className="min-h-0 flex-1 overflow-y-auto pr-1">
          <div className="grid auto-rows-max content-start grid-cols-1 gap-3 pb-2 sm:grid-cols-3">
            {offers.map((theme) => (
              <JumpstartThemeCard
                key={`${theme.setCode}:${theme.name}`}
                theme={theme}
                disabled={busy || rolling}
                showSetCode={showSetBadges}
                onSelect={handleThemeSelect}
              />
            ))}
          </div>
        </div>
      ) : (
        <div className="flex min-h-0 flex-1 flex-col gap-3">
          <div className="flex shrink-0 flex-wrap items-center gap-2">
            <div className="relative flex-1 min-w-[12rem]">
              <Search className="pointer-events-none absolute left-2.5 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
              <input
                type="text"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Search themes or cards…"
                className="h-9 w-full rounded-md border border-input bg-background pl-8 pr-3 text-ui-input text-foreground placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              />
            </div>
            <div className="flex items-center gap-1">
              {COLOR_FILTERS.map((c) => (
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
          <div
            className={cn(
              "min-h-0 flex-1 overflow-y-auto overscroll-contain pr-1",
              compact && "max-h-[24rem]",
            )}
          >
            <div className="grid auto-rows-max content-start grid-cols-1 gap-3 pb-2 sm:grid-cols-2 lg:grid-cols-3">
              {filteredThemes.map((theme) => {
                const isSelected =
                  firstPack?.name === theme.name && firstPack?.setCode === theme.setCode;
                return (
                  <JumpstartThemeCard
                    key={`${theme.setCode}:${theme.name}`}
                    theme={theme}
                    selected={isSelected}
                    disabled={busy}
                    showSetCode={showSetBadges}
                    onSelect={handleThemeSelect}
                  />
                );
              })}
            </div>
          </div>
        </div>
      )}

      <JumpstartThemeRestrictionDialog
        open={restrictDialogOpen}
        onOpenChange={setRestrictDialogOpen}
        themes={allThemesForSet}
        showSetCode={showSetBadges}
        allowedKeys={allowedKeys}
        onApply={handleApplyRestrictions}
      />
    </div>
  );
}
