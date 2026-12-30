// The network's part of the sidebar's status line: online, offline or local mode. How many requests run is in its
// tooltip; nothing animates.

import type { SidebarNetwork } from '../lib/components/Sidebar.svelte';
import type { CatalogStatus } from '../lib/api';
import { formatTime, t } from '../i18n';

export function sidebarNetwork(status: CatalogStatus, running: number): SidebarNetwork {
  if (status.kind === 'local_mode') {
    return { state: 'local', text: t('status-local'), title: t('network-title-local') };
  }
  if (status.kind === 'offline') {
    const time = formatTime(status.since_unix_ms);
    return { state: 'offline', text: t('status-offline'), title: t('network-title-offline', { time }) };
  }
  // Busy or changed: still online here; the catalog shows the banner (E4, E5).
  const title = running > 0 ? t('network-title-running', { count: running }) : t('network-title-online');
  return { state: 'online', text: t('status-online'), title };
}
