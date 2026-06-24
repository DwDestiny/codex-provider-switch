/** GEB-L3
 * Input: ProfileDto list and click handler
 * Output: DOM flyouts beside native model dropdown
 * Pos: assets/injector/src/flyout-menu.ts
 */

import type { ProfileDto } from "./bridge-client";

export function mountFlyouts(
  profiles: ProfileDto[],
  onSelect: (profileId: string, modelId: string) => void,
): void {
  for (const profile of profiles) {
    const root = document.createElement("div");
    root.setAttribute("data-cps-flyout", profile.id);
    root.setAttribute("data-cps-display-name", profile.display_name);
    for (const model of profile.models) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = model.label;
      btn.setAttribute("data-cps-profile-id", profile.id);
      btn.setAttribute("data-cps-model-id", model.id);
      btn.addEventListener("click", () => onSelect(profile.id, model.id));
      root.appendChild(btn);
    }
    document.body.appendChild(root);
  }
}