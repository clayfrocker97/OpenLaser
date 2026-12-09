// SPDX-License-Identifier: GPL-3.0-or-later

// A material at one thickness can have several recipes ("profiles"): the
// same gas with another nozzle, or the machine's own MLaser set beside the
// clean library. These name what tells them apart, so a picker never shows
// two buttons that read the same.

import type { RecipeView } from '../api';
import { quantity } from './units.svelte';
import { nozzleText, summaryLine } from './summary';

type Profiled = Pick<RecipeView, 'gas' | 'summary' | 'tags'>;

/** Where a bundled recipe came from: `Machine` for the MLaser set supplied with the machine. */
export function profileSource(recipe: Pick<RecipeView, 'tags'>): string | null {
  return recipe.tags.some((t) => /\bmachine\b/i.test(t)) ? 'Machine' : null;
}

/** The nozzle, `1.5 mm single`, or null when the recipe does not say. */
export const profileNozzle = (recipe: Pick<RecipeView, 'summary'>): string | null =>
  nozzleText(recipe.summary.setup.nozzle_diameter_mm, recipe.summary.setup.nozzle);

/** Gas, nozzle and source on one line: `Air · 1.5 mm single · Machine`. */
export function profileLabel(recipe: Profiled): string {
  const nozzle = profileNozzle(recipe);
  return [recipe.gas, nozzle ? `${nozzle} nozzle` : null, profileSource(recipe)].filter(Boolean).join(' · ');
}

/** The settings that differ most between profiles: speed, power and focus. */
export const profileSettings = (recipe: RecipeView): string => summaryLine(recipe, ['speed', 'duty', 'focus']);

/** Material, thickness and profile: `Stainless Steel · 1 mm · Air · 1.5 mm single nozzle · Machine`. */
export const profileTitle = (recipe: RecipeView | null | undefined): string =>
  recipe ? `${recipe.name} · ${quantity(recipe.thickness_mm, 'mm')} · ${profileLabel(recipe)}` : 'No material';

/** Profiles in a steady order: by gas, then nozzle, then the machine's set first. */
export function sortProfiles<T extends Profiled & Pick<RecipeView, 'thickness_mm'>>(recipes: readonly T[]): T[] {
  const nozzle = (r: T): string => profileNozzle(r) ?? '';
  return [...recipes].sort((a, b) =>
    a.thickness_mm - b.thickness_mm
    || a.gas.localeCompare(b.gas)
    || nozzle(a).localeCompare(nozzle(b), undefined, { numeric: true })
    || Number(profileSource(b) !== null) - Number(profileSource(a) !== null));
}

/** Among `candidates`, the one closest to `like`: the same gas, nozzle and
 * source where there is one, then the same gas, then a starred one. */
export function closestProfile(candidates: readonly RecipeView[], like: RecipeView | null): RecipeView | null {
  if (!candidates.length) return null;
  if (like) {
    const same = (r: RecipeView): boolean => r.gas === like.gas;
    const exact = candidates.find((r) => same(r) && profileNozzle(r) === profileNozzle(like) && profileSource(r) === profileSource(like));
    const gas = candidates.find(same);
    if (exact ?? gas) return exact ?? gas!;
  }
  return candidates.find((r) => r.favourite) ?? candidates[0]!;
}
