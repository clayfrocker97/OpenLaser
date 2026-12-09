<script lang="ts">
  import { distance, quantity, unitLabel } from '../../lib/units.svelte';
  import Modal from '../../components/Modal.svelte';
  import MaterialSummary from '../../components/MaterialSummary.svelte';
  import { api } from '../../api/client';
  import { server } from '../../stores/server.svelte';
  import { ui } from '../../stores/ui.svelte';
  import { explain, laserLabel } from '../../lib/format';
  import { pictureOf, materialsOf, materialKey } from '../../lib/materials';
  import { closestProfile, profileLabel, profileNozzle, profileSettings, profileSource, profileTitle, sortProfiles } from '../../lib/profile';
  import type { RecipeView } from '../../api';

  let { onclose }: { onclose: () => void } = $props();
  const doc = $derived(server.doc!);
  const recipes = $derived(doc.library.recipes);
  const recent = $derived.by(() => {
    const seen = new Set<string>();
    return [...doc.library.jobs].sort((a, b) => b.updated - a.updated).map((j) => j.recipe)
      // The job keeps its recipe's id; the key alone is shared by every
      // profile of a material, thickness and gas.
      .map((r) => recipes.find((x) => x.id === r.id) ?? recipes.find((x) => x.key === r.key))
      .filter((live): live is RecipeView => {
        if (!live || seen.has(live.id)) return false;
        seen.add(live.id);
        return true;
      })
      .slice(0, 5);
  });
  const materials = $derived(materialsOf(recipes));

  let pick = $state<RecipeView | null>(null);
  $effect(() => { if (!pick) pick = recipes.find((r) => r.id === doc.draft?.recipe?.id) ?? recipes[0] ?? null; });
  const group = $derived(pick ? recipes.filter((r) => materialKey(r) === materialKey(pick!)) : []);
  const thicknesses = $derived([...new Set(group.map((r) => r.thickness_mm))].sort((a, b) => a - b));
  const profiles = $derived(sortProfiles(group.filter((r) => r.thickness_mm === pick?.thickness_mm)));

  function choose(r: RecipeView): void { pick = r; }
  /** Another thickness, keeping the gas and nozzle chosen where it has them. */
  function thickness(t: number): void { pick = closestProfile(sortProfiles(group.filter((r) => r.thickness_mm === t)), pick) ?? pick; }
  const thicknessList = (rs: RecipeView[]): string => [...new Set(rs.map((r) => r.thickness_mm))].sort((a, b) => a - b).map(t => distance(t)).join(', ');
  const gasList = (rs: RecipeView[]): string => [...new Set(rs.map((r) => r.gas))].join(' / ');
  function use(): void {
    if (!pick) return;
    api.setRecipe(pick.id).then(() => { ui.say(`Job material: ${profileTitle(pick)}`); onclose(); }).catch((error) => ui.say(explain(error), true));
  }
</script>

<Modal title="Choose material for this job" wide {onclose}>
  <div class="sheet">
    <div class="sheet-list">
      {#if recent.length}<h3>Recent</h3><div class="recent">{#each recent as r}<button class="chip" class:on={pick?.id === r.id} onclick={() => choose(r)}>{profileTitle(r)}</button>{/each}</div>{/if}
      <h3 style="margin-top:6px">All materials</h3>
      {#each materials as m}
        {@const picture = pictureOf(m.name, m.recipes.find((r) => r.photo)?.photo)}
        <div class="mat-row" class:on={pick && materialKey(pick) === m.key} role="button" tabindex="0" onclick={() => choose(m.recipes[0]!)} onkeydown={(e) => { if (e.key === 'Enter') choose(m.recipes[0]!); }}>
          {#if picture}<img class="swatch" src={picture} alt="">{:else}<div class="swatch" style="background:var(--panel-2)"></div>{/if}
          <div><div class="name">{m.recipes.some((r) => r.favourite) ? '★ ' : ''}{m.name}</div><div
            class="meta">{laserLabel(m.recipes[0]!.laser)} · {thicknessList(m.recipes)} {unitLabel('mm')} · {gasList(m.recipes)}</div></div>
          <span class="tag">{m.recipes.length}</span>
        </div>
      {:else}
        <p class="muted">No recipes yet. Add one on the Materials page.</p>
      {/each}
    </div>
    <div class="sheet-side">
      {#if pick}
        {@const picture = pictureOf(pick.name, pick.photo)}
        <div class="side-title">{#if picture}<img class="swatch" src={picture} alt="">{:else}<div
          class="swatch" style="background:var(--panel-2)"></div>{/if}<div><h2>{pick.name}</h2><div class="muted">{laserLabel(pick.laser)}</div></div></div>
        <div class="field"><h3>Thickness</h3><div class="chips">{#each thicknesses as t}<button
          class="chip" class:on={t === pick.thickness_mm} onclick={() => thickness(t)}
        >{quantity(t, 'mm')}</button>{/each}</div></div>
        <div class="field">
          <h3>Profile</h3>
          {#if profiles.length > 1}<p class="profile-hint">{profiles.length} profiles at this thickness. They differ in assist gas, nozzle and settings: choose the one for the nozzle on the head.</p>{/if}
          <div class="profiles" role="radiogroup" aria-label="Profile">
            {#each profiles as r (r.id)}
              {@const nozzle = profileNozzle(r)}
              {@const source = profileSource(r)}
              <button class="profile" class:on={r.id === pick.id} role="radio" aria-checked={r.id === pick.id} aria-label={profileLabel(r)} onclick={() => choose(r)}>
                <span class="profile-head"><strong>{r.gas}</strong>{#if nozzle}<span>{nozzle} nozzle</span>{/if}{#if source}<span class="badge">{source}</span>{/if}{#if r.favourite}<span aria-label="Starred">★</span>{/if}</span>
                <span class="profile-settings">{profileSettings(r) || 'No cut settings'}</span>
              </button>
            {/each}
          </div>
        </div>
        <MaterialSummary source={pick} />
        <button class="btn btn-primary lg block use" onclick={use}><span>Use {pick.name} {quantity(pick.thickness_mm, 'mm')}</span><small class="use-profile">{profileLabel(pick)}</small></button>
        <button class="link" onclick={() => { onclose(); ui.selectedRecipe = pick!.id; ui.tab = 'materials'; }}>Edit recipes in the library</button>
      {/if}
    </div>
  </div>
</Modal>

<style>
  .profile-hint { margin: 0 0 8px; color: var(--ink-3); font-size: var(--t-sm); }
  .profiles { display: grid; gap: 8px; }
  .profile { display: grid; gap: 4px; text-align: left; min-height: var(--touch); padding: 10px 14px; border-radius: 12px; border: 1px solid var(--line); background: var(--panel-2); cursor: pointer; }
  .profile.on { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); background: var(--panel); }
  .profile-head { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 10px; }
  .profile-head strong { font-size: 15px; }
  .profile-settings { color: var(--ink-3); font-size: var(--t-sm); }
  .badge { padding: 1px 8px; border-radius: 999px; background: var(--accent); color: var(--accent-ink); font-size: 12px; font-weight: 600; }
  /* Two stacked lines that wrap inside the side panel's width. */
  .use { flex-direction: column; gap: 2px; padding: 8px 14px; white-space: normal; text-align: center; }
  .use-profile { font-weight: 500; font-size: 12px; opacity: .85; }
</style>
