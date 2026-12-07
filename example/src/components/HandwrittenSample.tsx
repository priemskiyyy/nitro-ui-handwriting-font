import type React from "react";
import type { FontAsset } from "nitro-ui-renderer";
import { Text } from "nitro-ui-renderer";
import {
  type ObservableValue,
  useHandwritingValue,
} from "nitro-ui-handwriting-font";

import { usePalette } from "hooks/usePalette";

type HandwrittenSampleProps = {
  sample: ObservableValue<string>;
  font: FontAsset;
};

/** What's typed in the composer, in the handwriting. Only this re-renders as it's typed. */
const HandwrittenSample: React.FunctionComponent<HandwrittenSampleProps> = ({
  sample,
  font,
}) => {
  const palette = usePalette();
  const text = useHandwritingValue(sample);

  return (
    // The font's own line spacing, which leaves room for its descenders: Android clips them on a tighter line height.
    <Text fontSize={46} color={palette.PEN} font={font}>
      {text}
    </Text>
  );
};

export default HandwrittenSample;
