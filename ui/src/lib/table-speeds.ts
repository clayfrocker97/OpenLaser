// The W table jog speeds: one setting for every screen and the wireless
// remote, saved at once from wherever it is edited.
import { api } from '../api/client';
import type { TableSpeeds } from '../api';
import { server } from '../stores/server.svelte';
import { ui } from '../stores/ui.svelte';
import { osk } from './osk.svelte';
import { explain } from './format';
import { quantity } from './units.svelte';

/** The fastest table jog the server accepts. */
export const MAX_TABLE_SPEED_MM_S = 100;

/** Asks for the slow or fast table speed and saves it for every screen. */
export function editTableSpeed(fast: boolean): void {
  const saved: TableSpeeds = { ...server.doc!.table_speeds };
  const key = fast ? 'fast_mm_s' : 'slow_mm_s';
  osk.number(fast ? 'Fast table jog' : 'Slow table jog', saved[key], 'mm/s', (value) => {
    const next = { ...saved, [key]: value };
    if (!(value > 0 && value <= MAX_TABLE_SPEED_MM_S)) {
      ui.say(`Use a speed above 0 and at most ${quantity(MAX_TABLE_SPEED_MM_S, 'mm/s')}.`, true);
      return;
    }
    if (next.fast_mm_s < next.slow_mm_s) {
      ui.say('The fast table jog cannot be slower than the slow one.', true);
      return;
    }
    api.saveTableSpeeds(next, saved).then(
      () => ui.say('Table jog speed saved.'),
      (error) => ui.say(explain(error), true),
    );
  });
}
