import { describe, expect, it } from 'vitest';
import { closestProfile, profileLabel, profileSource, profileTitle, sortProfiles } from './profile';
import type { RecipeView } from '../api';

const recipe = (id: string, gas: string, nozzle: string | null, tags: string[] = [], thickness_mm = 1, speed: string | null = '250'): RecipeView => ({
  id, laser: 'fiber', name: 'Stainless Steel', attributes: {}, film: null, thickness_mm, gas, photo: null, layer: 11, key: `${thickness_mm}${gas}`,
  summary: { speed, peak: '100', duty: '100', frequency: '5000', gas: '5', pressure: null, height: '0.5',
    setup: { nozzle_diameter_mm: nozzle, nozzle: nozzle ? 'single' : null, focus_mm: '-2', lens_mm: null }, pierce_stages: 0, smooth_pierce: false },
  note: '', tags, file_name: null, favourite: false, updated: 0 });

const clean15 = recipe('clean-1.5', 'Air', '1.5', ['AIR - 1.5S']);
const clean20 = recipe('clean-2.0', 'Air', '2.0', ['AIR - 2.0S']);
const machine = recipe('machine', 'Air', '1.5', ['AIR - 1.5S - Machine']);
const nitrogen = recipe('n2', 'N2', '2.0', ['N2 - 2.0S']);

describe('recipe profiles', () => {
  it('names what tells two profiles with the same gas apart', () => {
    expect(profileLabel(clean15)).toBe('Air · 1.5 mm single nozzle');
    expect(profileLabel(clean20)).toBe('Air · 2 mm single nozzle');
    expect(profileLabel(machine)).toBe('Air · 1.5 mm single nozzle · Machine');
    expect(new Set([clean15, clean20, machine, nitrogen].map(profileLabel)).size).toBe(4);
    expect(profileTitle(machine)).toBe('Stainless Steel · 1.00 mm · Air · 1.5 mm single nozzle · Machine');
    expect(profileTitle(null)).toBe('No material');
  });

  it('marks only the machine set as a source', () => {
    expect(profileSource(machine)).toBe('Machine');
    expect(profileSource(clean15)).toBeNull();
    expect(profileLabel(recipe('plain', 'Air', null))).toBe('Air');
  });

  it('orders by gas, then nozzle, with the machine set first', () => {
    expect(sortProfiles([nitrogen, clean20, clean15, machine]).map((r) => r.id)).toEqual(['machine', 'clean-1.5', 'clean-2.0', 'n2']);
  });

  it('keeps the gas, nozzle and source when the thickness changes', () => {
    const thicker = [recipe('t-clean-2.0', 'Air', '2.0', ['AIR - 2.0S'], 2), recipe('t-machine', 'Air', '1.5', ['AIR - 1.5S - Machine'], 2),
      recipe('t-n2', 'N2', '1.5', [], 2)];
    expect(closestProfile(thicker, machine)?.id).toBe('t-machine');
    expect(closestProfile(thicker, clean20)?.id).toBe('t-clean-2.0');
    expect(closestProfile(thicker, nitrogen)?.id).toBe('t-n2');
    expect(closestProfile(thicker, recipe('o2', 'O2', '1.2'))?.id).toBe('t-clean-2.0');
    expect(closestProfile([], machine)).toBeNull();
  });
});
