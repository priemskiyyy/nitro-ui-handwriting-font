import type React from "react";
import { Text, View } from "nitro-ui-renderer";
import { type FontMaker, useHandwritingValue } from "nitro-ui-handwriting-font";

import SpecimenTile from "components/SpecimenTile";
import { usePalette } from "hooks/usePalette";
import { useTapGesture } from "hooks/useTapGesture";
import { dismissKeyboard } from "utils/dismissKeyboard";
import { tileState } from "utils/tileState";

type SpecimenGridProps = {
  maker: FontMaker;
};

/** Every character on the template: grey until the scan reaches it, then in the handwriting once the font is made. */
const SpecimenGrid: React.FunctionComponent<SpecimenGridProps> = ({
  maker,
}) => {
  const palette = usePalette();
  const characters = Array.from(maker.characters);
  const progress = useHandwritingValue(maker.progress);
  const font = useHandwritingValue(maker.font);
  const tap = useTapGesture(dismissKeyboard);

  return (
    <View layout={{ gap: 12 }} gestureRecognizers={tap}>
      <Text fontSize={13} fontWeight="semibold" color={palette.INK_SOFT}>
        {`${characters.length.toString()} CHARACTERS`}
      </Text>
      <View
        layout={{
          flexDirection: "row",
          flexWrap: "wrap",
          marginHorizontal: -3,
        }}
      >
        {characters.map((character, index) => (
          <SpecimenTile
            key={character}
            character={character}
            index={index}
            state={tileState(progress, font, character, index)}
            font={font?.asset}
          />
        ))}
      </View>
    </View>
  );
};

export default SpecimenGrid;
