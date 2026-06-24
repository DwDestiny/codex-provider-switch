/** GEB-L3
 * Input: bridge /v1/profiles, user UI events
 * Output: mounted flyouts and switch requests
 * Pos: assets/injector/src/injector.ts — CDP bundle entry
 */

import {
  fetchProfiles,
  postSwitch,
  postSwitchOfficial,
} from "./bridge-client";
import { mountFlyouts } from "./flyout-menu";
import { watchNativeModelSelect } from "./native-model-watch";

export async function bootstrap(): Promise<void> {
  const profiles = await fetchProfiles();
  mountFlyouts(profiles, (profileId, modelId) => {
    void postSwitch(profileId, modelId);
  });
  watchNativeModelSelect(() => {
    void postSwitchOfficial();
  });
}

void bootstrap();