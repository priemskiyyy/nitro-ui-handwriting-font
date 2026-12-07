import type React from "react";
import { useKeyboardInset, View } from "nitro-ui-renderer";
import {
  type FontMaker,
  type MutableValue,
  useHandwritingValue,
} from "nitro-ui-handwriting-font";

import Button from "components/Button";
import Field from "components/Field";
import { usePalette } from "hooks/usePalette";
import { dismissKeyboard } from "utils/dismissKeyboard";

const FADE = 28;

type ComposerProps = {
  maker: FontMaker;
  sample: MutableValue<string>;
};

/** The field to try the font with, docked at the bottom and riding on the keyboard, with a Done button while it's up. */
const Composer: React.FunctionComponent<ComposerProps> = ({
  maker,
  sample,
}) => {
  const palette = usePalette();
  const font = useHandwritingValue(maker.font);
  const keyboardInset = useKeyboardInset();

  if (font === undefined) {
    return null;
  }

  return (
    <View
      layout={{
        flexDirection: "row",
        alignItems: "center",
        gap: 8,
        paddingHorizontal: 20,
        paddingVertical: 10,
      }}
      style={{ background: palette.DESK }}
    >
      {/* The list fades out above the composer, rather than being cut off by its edge. */}
      <View
        isUserInteractionEnabled={false}
        layout={{
          position: "absolute",
          top: -FADE,
          left: 0,
          right: 0,
          height: FADE,
        }}
        style={{
          background: {
            type: "linear-gradient",
            colors: [palette.DESK_CLEAR, palette.DESK],
          },
        }}
      />
      <Field
        defaultValue={sample.get()}
        placeholder="Type anything"
        lineCount={2}
        onChange={(text) => {
          sample.set(text);
        }}
      />
      {keyboardInset > 0 ? (
        <Button label="Done" kind="PRIMARY" onPress={dismissKeyboard} />
      ) : null}
    </View>
  );
};

export default Composer;
