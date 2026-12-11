// Unsaved edits of the Advanced editor, per file. They live here and not in the section's component, so leaving
// the section or the screen does not throw them away (decision 222). Closing the app does.

import type { EditedFile } from '../../lib/api';

export const drafts: Partial<Record<EditedFile, string>> = $state({});

/** Back to the file as it is on disk. */
export function dropDraft(file: EditedFile): void {
  drafts[file] = undefined;
}
