/** GEB-L3
 * Input: callback when user picks official GPT model
 * Output: subscription lifecycle (M2: DOM / event hook)
 * Pos: assets/injector/src/native-model-watch.ts
 */

export function watchNativeModelSelect(onOfficial: () => void): () => void {
  const handler = () => onOfficial();
  document.addEventListener("click", handler);
  return () => document.removeEventListener("click", handler);
}