/**
 * Hands what the person typed on the projects page ("New pattern") to the
 * project's Describe screen, which reads it once and then forgets it.
 * In-memory only: nothing is stored in the browser.
 */
export interface PendingStart {
  readonly text: string;
  /** The garment the person chose, or "" to let the assistant choose. */
  readonly draftId: string;
}

const pending = new Map<string, PendingStart>();

export function setPendingStart(projectId: string, start: PendingStart): void {
  if (start.text !== "" || start.draftId !== "") pending.set(projectId, start);
}

export function peekPendingStart(projectId: string): PendingStart | undefined {
  return pending.get(projectId);
}

export function clearPendingStart(projectId: string): void {
  pending.delete(projectId);
}
