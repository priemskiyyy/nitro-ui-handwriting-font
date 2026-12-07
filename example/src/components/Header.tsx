import type React from "react";
import { Text, View } from "nitro-ui-renderer";
import { type FontMaker, useHandwritingValue } from "nitro-ui-handwriting-font";

import { usePalette } from "hooks/usePalette";
import { useTapGesture } from "hooks/useTapGesture";
import { dismissKeyboard } from "utils/dismissKeyboard";

type HeaderProps = {
  maker: FontMaker;
};

/** The headline, which is written in the handwriting itself once there's a font. */
const Header: React.FunctionComponent<HeaderProps> = ({ maker }) => {
  const palette = usePalette();
  const font = useHandwritingValue(maker.font);
  const tap = useTapGesture(dismissKeyboard);

  return (
    <View layout={{ gap: 6 }} gestureRecognizers={tap}>
      <Text fontSize={13} fontWeight="semibold" color={palette.INK_SOFT}>
        OFFLINE, ON THIS PHONE
      </Text>
      {font === undefined ? (
        <Text fontSize={34} fontWeight="bold" color={palette.INK}>
          {"Your handwriting,\nas a real font."}
        </Text>
      ) : (
        <Text fontSize={46} color={palette.INK} font={font.asset}>
          {"Your handwriting,\nas a real font."}
        </Text>
      )}
    </View>
  );
};

export default Header;
