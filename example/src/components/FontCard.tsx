import type React from "react";
import { Text, View } from "nitro-ui-renderer";
import type {
  FontMaker,
  HandwrittenFont,
  ObservableValue,
} from "nitro-ui-handwriting-font";

import Button from "components/Button";
import Card from "components/Card";
import Field from "components/Field";
import HandwrittenSample from "components/HandwrittenSample";
import PhotoActions from "components/PhotoActions";
import { usePalette } from "hooks/usePalette";
import { describeFont } from "utils/describeFont";

type FontCardProps = {
  maker: FontMaker;
  font: HandwrittenFont;
  sample: ObservableValue<string>;
};

/**
 * The font made: its name and the way out to Font Book or Pages first, where the keyboard never covers them, then the
 * composer's text in the handwriting, and what making it took.
 */
const FontCard: React.FunctionComponent<FontCardProps> = ({
  maker,
  font,
  sample,
}) => {
  const palette = usePalette();
  const { summary, timings, missing } = describeFont(font);

  const exportFont = () => {
    maker.exportFont().catch((error: unknown) => {
      console.error(error);
    });
  };

  return (
    <Card>
      <View layout={{ flexDirection: "row", gap: 8, alignItems: "center" }}>
        <Field
          defaultValue={maker.family.get()}
          placeholder="Font name"
          lineCount={1}
          onChange={(text) => {
            maker.family.set(text);
          }}
        />
        <Button label="Export" kind="PRIMARY" onPress={exportFont} />
      </View>
      <HandwrittenSample sample={sample} font={font.asset} />
      <View layout={{ gap: 4 }}>
        <Text fontSize={15} fontWeight="semibold" color={palette.INK}>
          {summary}
        </Text>
        <Text fontSize={13} color={palette.INK_SOFT}>
          {timings}
        </Text>
        {missing === undefined ? null : (
          <Text fontSize={13} color={palette.INK_SOFT}>
            {missing}
          </Text>
        )}
      </View>
      <PhotoActions maker={maker} cameraKind="SECONDARY" />
    </Card>
  );
};

export default FontCard;
