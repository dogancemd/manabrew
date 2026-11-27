import { useState } from "react";
import { Check, Sparkles } from "lucide-react";
import { ManaSymbols } from "@/components/game/ManaSymbols";
import { useCard } from "@/stores/useScryfallStore";
import { cn } from "@/lib/utils";
import type { JumpstartThemeInfo } from "@/types/limited";

interface JumpstartThemeCardProps {
  theme: JumpstartThemeInfo;
  selected?: boolean;
  disabled?: boolean;
  showSetCode?: boolean;
  onSelect?: (theme: JumpstartThemeInfo) => void;
}

const THEME_RARITY_SETS = new Set(["JMP", "J22", "J25"]);

const THEME_RARITIES: Partial<Record<string, Record<string, string[]>>> = {
  MSH: {
    Common: [
      "agents of s.h.i.e.l.d.",
      "analyzed",
      "animal",
      "boosted",
      "caretakers",
      "conniving",
      "counterargument",
      "geniuses",
      "hydra",
      "iron man",
      "masters of evil",
      "rampaging",
      "returned",
      "speedy",
      "street level villains",
      "thor",
      "towering",
      "wakanda",
      "wild",
      "young avengers",
    ],
    Rare: [
      "armed",
      "atlantis",
      "battalion",
      "blink",
      "equipped",
      "fearless",
      "great lakes avengers",
      "heroes for hire",
      "incredible",
      "lethal",
      "mayhem",
      "precise",
      "pym particles",
      "soaring",
      "spider-verse",
      "thunderbolts",
      "trained",
      "uncanny",
      "vehicles",
      "web-slinging",
    ],
    "Mythic Rare": [
      "doom",
      "fantastic",
      "kang dynasty",
      "marvelous",
      "runaways",
      "savage lands",
      "scarlet",
      "squadron",
      "tenacious",
      "tricksters",
      "ultron",
    ],
  },
  TLA: {
    Common: [
      "adept",
      "alliance",
      "bounty hunter",
      "earth kingdom",
      "earth rumble",
      "earthbending",
      "firebending",
      "gliding",
      "hei bai",
      "hunting",
      "insurgent",
      "learning",
      "lessons",
      "powerful",
      "rebelling",
      "reinforced",
      "relentless",
      "soaring",
      "sparky sparky",
      "wise",
    ],
    Rare: [
      "adaptive",
      "airbending",
      "at the zoo",
      "bad advice",
      "bumi",
      "cabbages",
      "fire nation",
      "freedom fighters",
      "iroh",
      "musicians",
      "nightmares",
      "siege engines",
      "spirit",
      "underwater",
      "warriors",
    ],
    "Mythic Rare": [
      "aang",
      "azula",
      "katara",
      "kyoshi",
      "librarian",
      "ozai",
      "roku",
      "shrines",
      "swordmaster",
      "toph",
      "zuko",
    ],
  },
};

function themeRarity({ setCode, name, variantCount }: JumpstartThemeInfo): string | undefined {
  const rarities = THEME_RARITIES[setCode];
  if (rarities) {
    return Object.entries(rarities).find(([, themes]) => themes.includes(name.toLowerCase()))?.[0];
  }
  if (!THEME_RARITY_SETS.has(setCode)) return;
  if (variantCount === 1) return "Mythic Rare";
  if (variantCount === 2) return "Rare";
  if (variantCount === 4) return "Common";
}

const LOCAL_THEME_IMAGE_SETS = new Set([
  "JMP",
  "J22",
  "J25",
  "TLA",
  "MSH",
  "DMU",
  "BRO",
  "ONE",
  "MOM",
  "LTR",
]);

function localThemeImageUrl(theme: JumpstartThemeInfo): string | null {
  const code = theme.setCode.toUpperCase();
  if (!LOCAL_THEME_IMAGE_SETS.has(code)) return null;
  const slug = theme.name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return slug ? `/images/jumpstart/${code.toLowerCase()}/${slug}.jpg` : null;
}

export function JumpstartThemeCard({
  theme,
  selected = false,
  disabled = false,
  showSetCode = false,
  onSelect,
}: JumpstartThemeCardProps) {
  const localUrl = localThemeImageUrl(theme);
  const [localFailed, setLocalFailed] = useState(false);
  const preview = useCard(
    (!localUrl || localFailed) && theme.previewCard
      ? { name: theme.previewCard, setCode: theme.previewSetCode ?? undefined }
      : null,
  );
  const artUrl =
    localUrl && !localFailed ? localUrl : (preview?.uris.art_crop ?? preview?.uris.normal ?? null);
  const manaCost = theme.colors.map((c) => `{${c}}`).join("");

  const badge =
    themeRarity(theme) ?? `${theme.variantCount} variant${theme.variantCount === 1 ? "" : "s"}`;
  const Card = onSelect ? "button" : "div";

  return (
    <Card
      {...(onSelect && { type: "button", disabled, onClick: () => onSelect(theme) })}
      className={cn(
        "group relative flex flex-col overflow-hidden rounded-lg border text-left transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring motion-reduce:transition-none",
        selected
          ? "border-selection-border bg-selection text-selection-foreground"
          : "border-border/80 bg-card text-card-foreground hover:border-foreground/30 hover:bg-muted/40",
        disabled && "cursor-not-allowed opacity-50",
      )}
    >
      <div className="relative aspect-[16/9] w-full overflow-hidden bg-muted">
        {artUrl ? (
          <img
            src={artUrl}
            alt=""
            loading="lazy"
            onError={() => {
              if (localUrl && !localFailed) setLocalFailed(true);
            }}
            className="h-full w-full object-cover object-top transition-transform duration-200 group-hover:scale-[1.03] motion-reduce:transition-none"
          />
        ) : (
          <div className="flex h-full w-full items-center justify-center text-muted-foreground/40">
            <Sparkles className="h-7 w-7" aria-hidden="true" />
          </div>
        )}
        <div className="absolute right-2 top-2 flex items-center gap-1 rounded-full bg-background/85 px-2 py-0.5 text-ui-caption font-medium text-foreground">
          {badge}
        </div>
        {selected && (
          <div className="absolute left-2 top-2 flex h-6 w-6 items-center justify-center rounded-full bg-selection-border text-primary-foreground">
            <Check className="h-3.5 w-3.5" aria-hidden="true" />
          </div>
        )}
      </div>
      <div className="flex flex-1 flex-col gap-1.5 p-3">
        <div className="flex items-start justify-between gap-2">
          <span className="font-serif text-base font-semibold leading-tight text-foreground">
            {theme.name}
          </span>
          {manaCost && <ManaSymbols cost={manaCost} size="sm" className="shrink-0" />}
        </div>
        <div className="flex items-center justify-between gap-2 text-ui-meta text-muted-foreground">
          <span className="truncate">{theme.previewCard}</span>
          {showSetCode && (
            <span className="shrink-0 rounded bg-muted px-1.5 py-0.5 text-ui-caption font-medium text-foreground">
              {theme.setCode}
            </span>
          )}
        </div>
      </div>
    </Card>
  );
}
