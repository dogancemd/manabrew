import { resolveDeckCards } from "@/lib/limited.utils";
import type { JumpstartBuiltDeck, JumpstartThemeInfo } from "@/types/limited";
import type { Deck } from "@/protocol/deck";

export const ALL_JUMPSTART_SET_CODE = "ALL";

export function jumpstartThemeKey(theme: JumpstartThemeInfo): string {
  return `${theme.setCode}:${theme.name}`;
}

export async function buildJumpstartDeck(built: JumpstartBuiltDeck): Promise<Deck> {
  const cards = await resolveDeckCards(built.cards);
  return {
    name: built.name,
    format: "jumpstart",
    cards,
    sideboard: [],
  };
}
