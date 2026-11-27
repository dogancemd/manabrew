import { useCallback, useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";
import { toast } from "sonner";
import { useTopBarOverride } from "@/components/layout/TopBarOverride";
import {
  JumpstartPackPicker,
  type JumpstartPickMode,
} from "@/components/limited/JumpstartPackPicker";
import { useLimitedStore } from "@/stores/useLimitedStore";
import { useGameStore } from "@/stores/useGameStore";
import { buildJumpstartDeck } from "@/lib/jumpstart.utils";
import { ROUTES } from "@/lib/constants";
import type { JumpstartPackSelection } from "@/types/limited";

interface JumpstartRouteState {
  setCode?: string;
  pickMode?: JumpstartPickMode;
}

export default function Jumpstart() {
  const navigate = useNavigate();
  const location = useLocation();
  const routeState = (location.state as JumpstartRouteState | null) ?? null;
  const openJumpstartPacks = useLimitedStore((s) => s.openJumpstartPacks);
  const startGame = useGameStore((s) => s.startGame);
  const [launching, setLaunching] = useState(false);
  const [launchStatus, setLaunchStatus] = useState("Opening packs…");

  useTopBarOverride({
    title: "Jumpstart",
    onHome: () => navigate(ROUTES.PLAY),
  });

  const handleComplete = useCallback(
    async ({
      setCode,
      selections,
      allowedThemes,
    }: {
      setCode: string;
      selections: JumpstartPackSelection[];
      allowedThemes?: string[];
    }) => {
      setLaunching(true);
      setLaunchStatus("Opening packs…");
      try {
        const result = await openJumpstartPacks({
          setCode,
          selections,
          ...(allowedThemes ? { allowedThemes } : {}),
          opponentCount: 1,
        });
        const opponentBuilt = result.opponents[0];
        if (!opponentBuilt) {
          throw new Error("Could not generate an opponent Jumpstart deck.");
        }
        setLaunchStatus(`Shuffling ${result.player.name}…`);
        const [humanDeck, opponentDeck] = await Promise.all([
          buildJumpstartDeck(result.player),
          buildJumpstartDeck(opponentBuilt),
        ]);
        const started = startGame(
          "match",
          humanDeck,
          "jumpstart",
          undefined,
          [opponentDeck],
          "Forge",
        );
        navigate(ROUTES.PLAY, { state: { exitTo: ROUTES.JUMPSTART } });
        if (!(await started)) {
          navigate(ROUTES.JUMPSTART, { replace: true });
        }
      } catch (error) {
        toast.error(error instanceof Error ? error.message : String(error));
      } finally {
        setLaunching(false);
      }
    },
    [openJumpstartPacks, startGame, navigate],
  );

  return (
    <div className="flex h-full min-h-0 flex-col overflow-hidden px-4 py-4 sm:px-6 lg:px-8">
      <div className="mb-4">
        <h1 className="font-serif text-xl font-semibold text-foreground">
          Choose two Jumpstart packs
        </h1>
        <p className="mt-1 text-ui-body text-muted-foreground">
          Combine two 20-card themed packs into a 40-card deck and jump straight into a match
          against AI.
        </p>
      </div>
      <JumpstartPackPicker
        initialSetCode={routeState?.setCode}
        initialPickMode={routeState?.pickMode}
        busy={launching}
        busyLabel={launchStatus}
        onComplete={(result) => void handleComplete(result)}
      />
    </div>
  );
}
