<script lang="ts">
  import { distance, quantity, unitLabel } from '../lib/units.svelte';
  // The run side: the DRO, homing and origin, and the jog pad. An axis
  // moves while its button is held and a heartbeat renews the lease;
  // anything that could lose the release, a blur, a hidden page or a
  // cancelled pointer, releases too.
  import { onMount } from 'svelte';
  import { Hold } from '../lib/hold';
  import SheetPosition from '../components/SheetPosition.svelte';
  import GoToXy from '../components/GoToXy.svelte';
  import HoldButton from '../components/HoldButton.svelte';
  import { api } from '../api/client';
  import { server } from '../stores/server.svelte';
  import { ui } from '../stores/ui.svelte';
  import { explain, laserLabel } from '../lib/format';
  import { access } from '../lib/access.svelte';
  import { plain } from '../lib/plain';
  import { editTableSpeed } from '../lib/table-speeds';

  const doc = $derived(server.doc!);
  const machine = $derived(doc.machine);
  const feedback = $derived(machine.feedback);
  const origin = $derived(doc.draft?.origin ?? null);
  const readiness = $derived.by(() => {
    if (access.canControl) return doc.readiness;
    const closed = { ok: false, reason: 'Take control to move the machine' };
    return {
      ...doc.readiness, home: closed, position: closed, calibrate: closed, jog: closed,
      xy_jog: [[closed, closed], [closed, closed]], head_up: closed, head_down: closed, frame: closed,
    };
  });
  const headEnabled = $derived(doc.bindings?.head_enabled ?? false);
  const headJog = $derived(doc.bindings?.outputs.head_jog ?? false);
  const fresh = $derived(doc.machine.connection.state === 'connected' && !!feedback && feedback.age_ms <= 1000);
  const homed = $derived(fresh && doc.machine.session.homed && feedback?.referenced.every(Boolean));
  const headHomed = $derived(fresh && feedback?.head.referenced);
  const sourceLabel = $derived(doc.mode ? laserLabel(doc.mode) : 'Not selected');

  const work = $derived.by(() => {
    if (!feedback) return null;
    const [x, y, z] = feedback.position_mm;
    return origin ? [x - origin[0], y - origin[1], z] : [x, y, z];
  });

  async function call(action: () => Promise<unknown>): Promise<void> {
    try { await action(); } catch (error) { ui.say(explain(error), true); }
  }

  type Axis = 0 | 1 | 'z' | 'w';
  const tableSpeed = $derived(doc.table_speeds[ui.jogFast ? 'fast_mm_s' : 'slow_mm_s']);
  let auxiliary = $state<'z' | 'w'>('z');
  const tableEnabled = $derived(doc.bindings?.table_maximum_mm != null);
  const auxiliaryUp = $derived(auxiliary === 'z' ? headJog && readiness.head_up.ok : tableEnabled && readiness.jog.ok);
  const auxiliaryDown = $derived(auxiliary === 'z' ? headJog && readiness.head_down.ok : tableEnabled && readiness.jog.ok);
  function selectAuxiliary(axis: 'z' | 'w'): void { held.cancel(); auxiliary = axis; }
  const held = new Hold({
    heartbeat: (lease) => api.machine('heartbeat', { lease }),
    release: (lease) => api.machine('release', { lease }),
  }, (error) => ui.say(explain(error), true), () => server.link && access.canControl);
  onMount(() => held.mount());
  $effect(() => {
    if (!server.link || !access.canControl) {
      held.cancel();
    }
  });
  // Every key jogs only while held (DESIGN.md rule 5): the lease renews
  // while the finger stays down and the controller stops when it lifts.
  function press(event: PointerEvent, axis: Axis, positive: boolean, diagonal?: boolean): void {
    held.press(event, (lease) => axis === 'w' ? api.machine('table', { lease, table: { positive, speed_mm_s: tableSpeed } })
      : axis === 'z' ? api.machine('outputs', { lease, output: { kind: 'head_jog', up: positive, fast: ui.jogFast } })
      : api.machine('jog', { lease, jog: { axis, positive, step_mm: null, fast: ui.jogFast, diagonal } }));
  }
  /** A diagonal needs both of its directions, and never recovers a limit. */
  const diagonalOk = (xPositive: boolean, yPositive: boolean) =>
    !readiness.xy_recovery && readiness.xy_jog[0]![Number(xPositive)]!.ok && readiness.xy_jog[1]![Number(yPositive)]!.ok;
  let goingTo = $state(false);

  // Why a control is unavailable is on the Run page's status line.
  const originGate = $derived(readiness.position.ok && !origin ? { ok: false, reason: 'set a job origin first' } : readiness.position);

  const canJog = $derived(readiness.xy_jog.some(axis => axis.some(direction => direction.ok)));
  const jogTitle = $derived(canJog ? '' : plain(readiness.jog.reason).text);
  const jogSpeed = $derived(doc.bindings?.jog_speed[ui.jogFast ? 1 : 0]);
  const jogSpeedText = $derived(jogSpeed != null
    ? quantity(readiness.xy_recovery ? Math.min(1, jogSpeed) : jogSpeed, 'mm/s')
    : 'tap to switch');
  /** The arrow's rotation on a diagonal jog key, in degrees. */
  const cornerTurn = (xPositive: boolean, yPositive: boolean): number =>
    yPositive ? (xPositive ? 45 : -45) : (xPositive ? 135 : -135);
</script>

{#snippet key(axis: Axis, positive: boolean, icon: string, label: string, enabled: boolean)}
  <button onpointerdown={(event) => press(event, axis, positive)} disabled={!enabled}><i class="ic {icon}"></i><small>{label}</small></button>
{/snippet}
{#snippet corner(xPositive: boolean, yPositive: boolean)}
  {@const label = `${xPositive ? 'X+' : 'X−'} ${yPositive ? 'Y+' : 'Y−'}`}
  <button
    class="diagonal"
    style:--turn="{cornerTurn(xPositive, yPositive)}deg"
    aria-label="Jog {label}"
    onpointerdown={(event) => press(event, 0, xPositive, yPositive)}
    disabled={!diagonalOk(xPositive, yPositive)}
  ><i class="ic ic-arrow-up"></i></button>
{/snippet}

<aside class="panel side run-side">
 <div class="run-side-scroll">
  {#if doc.remote.detail}
    <p class="remote-status" role="status">{doc.remote.detail}</p>
  {/if}
  {#if machine.program?.state === 'held' && doc.recovery?.pause_position}
    <div class="pause-position" role="status">
      <strong>Paused at X {distance(doc.recovery.pause_position[0])} · Y {distance(doc.recovery.pause_position[1])} {unitLabel('mm')}</strong>
      <span>You can move the head. Resume returns to this saved position.</span>
    </div>
  {/if}
  {#if !machine.program || !['running', 'finishing', 'held'].includes(machine.program.state)}<SheetPosition compact />{/if}
  <div class="dro">
    {#each [['X', 0], ['Y', 1], ['Z', 2]] as [name, i]}
      {@const reading = work ? distance(work[i as number]!) : '—'}
      <div class="cell" class:off={!work}>
        <div class="ax"><span>{name} <small>{unitLabel('mm')}</small></span></div>
        <div class="val" style:--characters={Math.max(6, reading.length)}>{reading}</div>
        <div class="mach">{#if feedback}M {distance(feedback.position_mm[i as number]!)}{:else}—{/if}</div>
      </div>
    {/each}
  </div>

  <div class="row motion-actions">
    <HoldButton
      class="btn btn-move"
      onhold={() => call(() => api.machine('home'))}
      disabled={!readiness.home.ok}
      title={plain(readiness.home.reason).text}
    ><i class="ic ic-home"></i>Home</HoldButton>
    <HoldButton
      class="btn btn-move"
      onhold={() => call(() => api.machine('go-origin', { fast: ui.jogFast }))}
      disabled={!originGate.ok}
      title={plain(originGate.reason).text}
    >Go origin</HoldButton>
    <HoldButton
      class="btn btn-move"
      label="Calibrate Z"
      onhold={() => call(() => api.machine('calibrate'))}
      disabled={!readiness.calibrate.ok}
      title={plain(readiness.calibrate.reason).text}
    >Calibrate Z</HoldButton>
  </div>
  <div class="frame-row">
    <HoldButton
      class="btn btn-move frame-action"
      onhold={() => call(() => api.machine('frame'))}
      disabled={!readiness.frame.ok}
      title={plain(readiness.frame.reason).text}
    ><i class="ic ic-frame"></i>Frame · laser off</HoldButton>
    <button class="btn btn-ghost go-xy" disabled={!readiness.position.ok} title={plain(readiness.position.reason).text} onclick={() => (goingTo = true)}>
      Go to X/Y…
    </button>
  </div>

  <div class="jogblock">
    <div class="jog" class:disabled={!canJog} title={jogTitle}>
      {@render corner(false, true)}{@render key(1, true, 'ic-arrow-up', 'Y+', readiness.xy_jog[1]![1]!.ok)}{@render corner(true, true)}
      {@render key(0, false, 'ic-arrow-left', 'X−', readiness.xy_jog[0]![0]!.ok)}
      <button class="hub" onclick={() => (ui.jogFast = !ui.jogFast)} title="Tap to switch speed">
        <strong>{ui.jogFast ? 'Fast' : 'Slow'}</strong>
        <small>{jogSpeedText}</small>
      </button>
      {@render key(0, true, 'ic-arrow-right', 'X+', readiness.xy_jog[0]![1]!.ok)}
      {@render corner(false, false)}{@render key(1, false, 'ic-arrow-down', 'Y−', readiness.xy_jog[1]![0]!.ok)}{@render corner(true, false)}
    </div>
    <div class="zcol">
      {@render key(auxiliary, true, 'ic-arrow-up', auxiliary === 'z' ? 'Z up' : 'W+', auxiliaryUp)}
      <button
        class="hub"
        onclick={() => selectAuxiliary(auxiliary === 'z' ? 'w' : 'z')}
        aria-label={auxiliary === 'z' ? 'Z head; switch to W table' : 'W table; switch to Z head'}
        title={auxiliary === 'z' ? 'Tap for W table' : 'Tap for Z head'}
      >
        <strong>{auxiliary.toUpperCase()}</strong>
        <small>{auxiliary === 'z' ? 'Head' : 'Table'}</small>
        <small>Tap for {auxiliary === 'z' ? 'W' : 'Z'}</small>
      </button>
      {@render key(auxiliary, false, 'ic-arrow-down', auxiliary === 'z' ? 'Z down' : 'W−', auxiliaryDown)}
    </div>
  </div>
  {#if readiness.xy_recovery}
    <p class="muted auxiliary-hint" role="status">
      X/Y limit recovery: hold an available direction to move away up to 1 mm at 1 mm/s or slower.
      Release between presses. Once clear, use Home.
    </p>
  {/if}
  {#if auxiliary === 'w'}
    {#if tableEnabled}
      <div class="table-readout">
        <span>W <strong>{quantity(feedback?.table_mm, 'mm')}</strong></span>
        <button class="btn btn-ghost" onclick={() => editTableSpeed(ui.jogFast)} title="Saved for every screen and the remote">
          {ui.jogFast ? 'Fast' : 'Slow'} {quantity(tableSpeed, 'mm/s')}
        </button>
      </div>
    {:else}<p class="muted auxiliary-hint">W table motion is not enabled in the loaded machine configuration.</p>{/if}
  {:else if !headEnabled}<p class="muted auxiliary-hint">No head controller configured.</p>
  {:else if readiness.head_recovery}
    <p class="muted auxiliary-hint" role="status">
      Z limit recovery: hold the available direction to move up to 1 mm at 1 mm/s or slower.
      Release between presses. Once clear, use Home.
    </p>
  {/if}
 </div>
</aside>
{#if goingTo}<GoToXy onclose={() => (goingTo = false)} />{/if}

<style>
  .run-side { padding:12px; }
  .remote-status { margin:0; font-size:var(--t-sm); color:var(--ink-2); }
  .pause-position { display:flex; flex-direction:column; gap:5px; padding:10px; border:1px solid var(--hold); border-radius:9px; font-size:var(--t-sm); }
  .pause-position span { color:var(--ink-3); line-height:1.4; }
  .run-side-scroll { flex:1; min-height:0; overflow-y:auto; display:flex; flex-direction:column; gap:8px; padding-right:2px; }
  .run-side-scroll > :global(*) { flex-shrink:0; }
  .motion-actions :global(.btn) { min-width:0; padding:0 6px; font-size:var(--t-sm); }
  .dro .cell { container-type:inline-size; padding:6px 8px; height:76px; gap:1px; }
  .dro .val { font-size:max(var(--t-sm), min(var(--t-xl), calc(100cqw / var(--characters) / .64))); line-height:1.15; overflow:visible; white-space:nowrap; }
  .dro .mach { font-size:var(--t-sm); line-height:1.2; color:var(--ink-3); text-align:right; font-variant-numeric:tabular-nums; white-space:nowrap; }
  .run-side-scroll :global(.frame-action) { width:100%; min-height:52px; font-size:var(--t-base); }
  .jogblock { flex:1 0 204px; display: grid; grid-template-columns: minmax(0, 3fr) minmax(88px, 1fr); gap: 12px; }
  .jog { height: auto; grid-template-rows:repeat(3,minmax(64px,1fr)); }
  .zcol { grid-template-columns: minmax(0, 1fr); grid-template-rows:repeat(3,minmax(64px,1fr)); }
  .zcol > * { grid-column: 1; }
  .auxiliary-hint { font-size: var(--t-sm); color: var(--ink-3); }
  .frame-row { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 1fr); gap: 8px; }
  .frame-row .go-xy { min-height: 52px; }
  .jog .diagonal .ic { transform: rotate(var(--turn)); }
  .table-readout { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
</style>
