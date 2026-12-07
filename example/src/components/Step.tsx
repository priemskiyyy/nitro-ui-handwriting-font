import type React from "react";
import { Text, View } from "nitro-ui-renderer";

import { usePalette } from "hooks/usePalette";

type StepProps = {
  number: number;
  title: string;
  detail: string;
};

const Step: React.FunctionComponent<StepProps> = ({
  number,
  title,
  detail,
}) => {
  const palette = usePalette();

  return (
    <View layout={{ flexDirection: "row", gap: 14, alignItems: "center" }}>
      <View
        layout={{
          width: 32,
          height: 32,
          alignItems: "center",
          justifyContent: "center",
        }}
        style={{ background: palette.TRACK, cornerRadius: 16 }}
      >
        <Text fontSize={15} fontWeight="semibold" color={palette.PEN}>
          {number.toString()}
        </Text>
      </View>
      <View layout={{ flex: 1, gap: 2 }}>
        <Text fontSize={17} fontWeight="semibold" color={palette.INK}>
          {title}
        </Text>
        <Text fontSize={14} color={palette.INK_SOFT}>
          {detail}
        </Text>
      </View>
    </View>
  );
};

export default Step;
