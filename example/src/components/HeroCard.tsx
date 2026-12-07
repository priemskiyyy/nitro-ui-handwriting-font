import type React from "react";
import {
  type FontMaker,
  type ObservableValue,
  useHandwritingValue,
} from "nitro-ui-handwriting-font";

import FontCard from "components/FontCard";
import ProgressCard from "components/ProgressCard";
import StartCard from "components/StartCard";
import { assertUnreachable } from "utils/assertUnreachable";

type HeroCardProps = {
  maker: FontMaker;
  sample: ObservableValue<string>;
};

/** The card at the top: how to start, a scan under way, or the font it made. */
const HeroCard: React.FunctionComponent<HeroCardProps> = ({
  maker,
  sample,
}) => {
  const progress = useHandwritingValue(maker.progress);
  const font = useHandwritingValue(maker.font);

  if (
    progress.status === "FINDING" ||
    progress.status === "TRACING" ||
    progress.status === "BUILDING"
  ) {
    return (
      <ProgressCard progress={progress} boxCount={maker.characters.length} />
    );
  }
  if (progress.status === "FAILED") {
    return <StartCard maker={maker} failure={progress.message} />;
  }
  if (progress.status === "IDLE") {
    return <StartCard maker={maker} />;
  }
  if (progress.status === "READY") {
    return font === undefined ? null : (
      <FontCard maker={maker} font={font} sample={sample} />
    );
  }
  return assertUnreachable(progress);
};

export default HeroCard;
