import type React from "react";
import { Text, View } from "nitro-ui-renderer";
import type { FontMaker } from "nitro-ui-handwriting-font";

import Card from "components/Card";
import PhotoActions from "components/PhotoActions";
import Step from "components/Step";
import { usePalette } from "hooks/usePalette";

type StartCardProps = {
  maker: FontMaker;
  /** Why the last photo made no font. */
  failure?: string;
};

/** How to make a font, before the first one, or after a photo that didn't work. */
const StartCard: React.FunctionComponent<StartCardProps> = ({
  maker,
  failure,
}) => {
  const palette = usePalette();

  return (
    <Card>
      <Step
        number={1}
        title="Print the template"
        detail={`A4, a box for each of ${maker.characters.length.toString()} characters`}
      />
      <Step
        number={2}
        title="Fill it in with a dark pen"
        detail="On the baseline, the way you always write"
      />
      <Step
        number={3}
        title="Photograph the page"
        detail="With all four black corners in the picture"
      />
      {failure === undefined ? null : (
        <View
          layout={{ padding: 14 }}
          style={{ background: palette.ERROR_BACKGROUND, cornerRadius: 16 }}
        >
          <Text fontSize={15} color={palette.ERROR}>
            {failure}
          </Text>
        </View>
      )}
      <PhotoActions maker={maker} cameraKind="PRIMARY" />
    </Card>
  );
};

export default StartCard;
