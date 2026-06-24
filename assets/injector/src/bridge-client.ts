/** GEB-L3
 * Input: bridge base URL
 * Output: typed fetch helpers for /v1/*
 * Pos: assets/injector/src/bridge-client.ts
 */

export const BRIDGE_BASE = "http://127.0.0.1:57331";

export type ProfileModel = { id: string; label: string };
export type ProfileDto = {
  id: string;
  display_name: string;
  models: ProfileModel[];
};

export async function fetchProfiles(): Promise<ProfileDto[]> {
  const res = await fetch(`${BRIDGE_BASE}/v1/profiles`);
  if (!res.ok) throw new Error(`profiles ${res.status}`);
  const body = (await res.json()) as { profiles: ProfileDto[] };
  return body.profiles;
}

export async function postSwitch(
  profileId: string,
  modelId: string,
): Promise<void> {
  const res = await fetch(`${BRIDGE_BASE}/v1/switch`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ profile_id: profileId, model_id: modelId }),
  });
  if (!res.ok) throw new Error(`switch ${res.status}`);
}

export async function postSwitchOfficial(modelId = "gpt-5.5"): Promise<void> {
  const res = await fetch(`${BRIDGE_BASE}/v1/switch/official`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ model_id: modelId }),
  });
  if (!res.ok) throw new Error(`switch official ${res.status}`);
}