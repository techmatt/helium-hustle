// (621) "Open folder", on the Programs Library's header and the Cortex's Talents library's: shows the
// folder that holds the library's files (libraryFolder.ts) in Explorer. Drawn only where the local
// server answers, so never on the public build.

import { folderOf, openFolder } from '../libraryFolder';
import { PanelLine } from './common';
import { tip } from './helpText';
import { panelText } from '../panelText';

export function OpenFolder({ kind, btn }: { kind: 'programs' | 'talents'; btn: string }) {
  const folder = folderOf(kind);
  if (folder === null) return null;
  return (
    <button
      type="button"
      class={btn}
      data-testid={`open-folder-${kind}`}
      {...tip(panelText('library.open_folder_tip', { folder }))}
      onClick={() => void openFolder(kind)}
    >
      <PanelLine id="library.open_folder" />
    </button>
  );
}
