import type React from "react";
import { Text, View } from "nitro-ui-renderer";
import type { FontProgress } from "nitro-ui-handwriting-font";

import Card from "components/Card";
import { usePalette } from "hooks/usePalette";
import { assertUnreachable } from "utils/assertUnreachable";

type ProgressCardProps = {
  progress: Extract<
    FontProgress,
    { status: "FINDING" | "TRACING" | "BUILDING" }
  >;
  boxCount: number;
};

/** The letters counting up as they're traced, the one traced last, and the step under way. */
const ProgressCard: React.FunctionComponent<ProgressCardProps> = ({
  progress,
  boxCount,
}) => {
  const palette = usePalette();

  const { tracedCount, character, step } = (() => {
    if (progress.status === "FINDING") {
      return { tracedCount: 0, character: "", step: "Finding the page" };
    }
    if (progress.status === "TRACING") {
      return {
        tracedCount: progress.tracedCount,
        character: progress.character ?? "",
        step: "Tracing your letters",
      };
    }
    if (progress.status === "BUILDING") {
      return {
        tracedCount: boxCount,
        character: "",
        step: "Compiling the font",
      };
    }
    return assertUnreachable(progress);
  })();

  return (
    <Card>
      <View layout={{ flexDirection: "row", alignItems: "flex-end" }}>
        <View layout={{ flex: 1 }}>
          <Text fontSize={64} fontWeight="bold" color={palette.INK}>
            {tracedCount.toString()}
          </Text>
          <Text fontSize={15} color={palette.INK_SOFT}>
            {`of ${boxCount.toString()} letters`}
          </Text>
        </View>
        <Text fontSize={64} color={palette.PEN}>
          {character}
        </Text>
      </View>
      <View
        layout={{ flexDirection: "row", height: 6, overflow: "hidden" }}
        style={{ background: palette.TRACK, cornerRadius: 3 }}
      >
        <View
          layout={{ flex: tracedCount }}
          style={{ background: palette.PEN, cornerRadius: 3 }}
        />
        <View layout={{ flex: boxCount - tracedCount }} />
      </View>
      <Text fontSize={15} fontWeight="semibold" color={palette.INK_SOFT}>
        {`${step}…`}
      </Text>
    </Card>
  );
};

export default ProgressCard;
