import type React from "react";
import { View } from "nitro-ui-renderer";
import type { FontMaker } from "nitro-ui-handwriting-font";

import Button from "components/Button";
import type { ButtonKind } from "types/ButtonKind";
import { printTemplate } from "utils/printTemplate";

type PhotoActionsProps = {
  maker: FontMaker;
  cameraKind: ButtonKind;
};

const PhotoActions: React.FunctionComponent<PhotoActionsProps> = ({
  maker,
  cameraKind,
}) => (
  <View layout={{ flexDirection: "row", gap: 8 }}>
    <Button
      label="Camera"
      kind={cameraKind}
      flex={1}
      onPress={() => {
        maker.choosePhoto("CAMERA");
      }}
    />
    <Button
      label="Photos"
      kind="SECONDARY"
      flex={1}
      onPress={() => {
        maker.choosePhoto("LIBRARY");
      }}
    />
    <Button
      label="Template"
      kind="SECONDARY"
      flex={1}
      onPress={printTemplate}
    />
  </View>
);

export default PhotoActions;
