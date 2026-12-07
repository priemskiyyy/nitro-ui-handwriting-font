import type React from "react";
import { View } from "nitro-ui-renderer";

import { usePalette } from "hooks/usePalette";

type CardProps = {
  children: React.ReactNode;
};

/** A sheet of paper lying on the desk. */
const Card: React.FunctionComponent<CardProps> = ({ children }) => {
  const palette = usePalette();

  return (
    <View
      layout={{ padding: 20, gap: 18 }}
      style={{
        background: palette.CARD,
        cornerRadius: 28,
        boxShadow: [
          { offsetX: 0, offsetY: 12, blurRadius: 32, color: palette.SHADOW },
        ],
      }}
    >
      {children}
    </View>
  );
};

export default Card;
