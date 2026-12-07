import type React from "react";
import { useEffect, useRef } from "react";
import type { FontAsset, ViewRef } from "nitro-ui-renderer";
import { Text, View } from "nitro-ui-renderer";

import { usePalette } from "hooks/usePalette";
import type { TileState } from "types/TileState";
import { assertUnreachable } from "utils/assertUnreachable";

type SpecimenTileProps = {
  character: string;
  index: number;
  state: TileState;
  /** The font a written box shows its character in. */
  font?: FontAsset;
};

/** Seconds between one tile springing in and the next, so a new font sweeps across the grid in under a second. */
const REVEAL_STAGGER = 0.01;

const SpecimenTile: React.FunctionComponent<SpecimenTileProps> = ({
  character,
  index,
  state,
  font,
}) => {
  const palette = usePalette();
  const tile = useRef<ViewRef | null>(null);
  const isWritten = state === "WRITTEN";

  // Each new font springs in, tile after tile, in the order the template has them.
  useEffect(() => {
    const view = tile.current;
    if (!isWritten || view === null) {
      return;
    }
    view.opacity = 0;
    view.setScale(0.5, 0.5, 1);
    const reveal = view.animateSpring(0.55, 0.62, () => {
      view.opacity = 1;
      view.setScale(1, 1, 1);
    });
    reveal.startAnimation(index * REVEAL_STAGGER);
    return () => {
      reveal.stopAnimation();
    };
  }, [isWritten, font, index]);

  const colors = (() => {
    if (state === "WAITING") {
      return { background: palette.TRACK, ink: palette.INK_FAINT };
    }
    if (state === "TRACED") {
      return { background: palette.CARD, ink: palette.INK };
    }
    if (state === "WRITTEN") {
      return { background: palette.CARD, ink: palette.PEN };
    }
    if (state === "MISSING") {
      return { background: palette.DESK, ink: palette.INK_FAINT };
    }
    return assertUnreachable(state);
  })();

  return (
    <View layout={{ width: "12.5%", aspectRatio: 1, padding: 3 }}>
      <View
        ref={tile}
        layout={{ flex: 1, alignItems: "center", justifyContent: "center" }}
        style={{ background: colors.background, cornerRadius: 12 }}
      >
        <Text
          fontSize={isWritten ? 30 : 20}
          color={colors.ink}
          font={isWritten ? font : undefined}
        >
          {character}
        </Text>
      </View>
    </View>
  );
};

export default SpecimenTile;
