<script lang="ts">
  import Icon from '../components/Icon.svelte';
  import type { IconName } from '../lib/icons';

  // Step 2 mock stats. Live values come from get_gpu_stats in a later step.
  const gauges = [
    { label: 'GPU', value: 3, unit: '%' },
    { label: 'CPU', value: 9, unit: '%' },
    { label: 'RAM', value: 18, unit: '%' }
  ];
  const RING_R = 34;
  const RING_C = 2 * Math.PI * RING_R;

  const fpsHistory = [60, 60, 59, 60, 60, 58, 60, 60, 60, 59, 60, 60, 57, 60, 60, 59, 60, 60, 58, 60, 60, 60, 59, 60, 60, 60];
  const fpsMin = 50;
  const fpsMax = 65;
  const SW = 320;
  const SH = 90;
  const fpsPoints = fpsHistory
    .map((v, i) => {
      const x = (i / (fpsHistory.length - 1)) * SW;
      const y = SH - 8 - ((v - fpsMin) / (fpsMax - fpsMin)) * (SH - 16);
      return `${x.toFixed(1)},${y.toFixed(1)}`;
    })
    .join(' ');
  const fpsArea = `0,${SH} ${fpsPoints} ${SW},${SH}`;

  const week = [
    { day: 'Mon', hours: 3.2 },
    { day: 'Tue', hours: 5.1 },
    { day: 'Wed', hours: 4.4 },
    { day: 'Thu', hours: 6.8 },
    { day: 'Fri', hours: 5.9 },
    { day: 'Sat', hours: 7.5 },
    { day: 'Sun', hours: 4.2 }
  ];
  const weekMax = 8;

  const badges: { name: string; desc: string; icon: IconName; unlocked: boolean }[] = [
    { name: 'First Apply', desc: 'Applied your first wallpaper', icon: 'star', unlocked: true },
    { name: 'Try 6 Wallpapers', desc: 'Tried all six signature shaders', icon: 'layers', unlocked: true },
    { name: 'Use 7 Days', desc: '3 of 7 days with AuraWall', icon: 'calendar', unlocked: false }
  ];

  const tiles = [
    { label: 'Total hours used', value: '42.5 h' },
    { label: 'GPU saved', value: `${Math.round(((15 - 3) / 15) * 100)}%` },
    { label: 'Favorite wallpaper', value: 'Kala' }
  ];
</script>

<section class="route">
  <header class="head">
    <div>
      <h1>Stats</h1>
      <p>Mock numbers for Step 2 · live stats will come from get_gpu_stats</p>
    </div>
  </header>

  <div class="tiles">
    {#each tiles as t (t.label)}
      <div class="tile card">
        <span>{t.label}</span>
        <strong>{t.value}</strong>
      </div>
    {/each}
  </div>

  <div class="split">
    <div class="card gauges-card">
      <h2>System usage</h2>
      <div class="gauges">
        {#each gauges as g (g.label)}
          <div class="gauge">
            <svg width="88" height="88" viewBox="0 0 88 88" aria-hidden="true">
              <circle cx="44" cy="44" r={RING_R} fill="none" stroke="color-mix(in srgb, var(--aw-text) 10%, transparent)" stroke-width="7" />
              <circle
                cx="44"
                cy="44"
                r={RING_R}
                fill="none"
                stroke="var(--aw-accent)"
                stroke-width="7"
                stroke-linecap="round"
                stroke-dasharray={`${((g.value / 100) * RING_C).toFixed(1)} ${RING_C.toFixed(1)}`}
                transform="rotate(-90 44 44)"
              />
            </svg>
            <div class="gauge-val">
              <strong>{g.value}{g.unit}</strong>
              <span>{g.label}</span>
            </div>
          </div>
        {/each}
      </div>
    </div>

    <div class="card spark-card">
      <div class="card-head">
        <h2>FPS history</h2>
        <span class="chip">60 fps target</span>
      </div>
      <svg class="spark" viewBox={`0 0 ${SW} ${SH}`} preserveAspectRatio="none" role="img" aria-label="FPS history, steady at 60 fps">
        <polygon points={fpsArea} fill="color-mix(in srgb, var(--aw-accent) 16%, transparent)" />
        <polyline points={fpsPoints} fill="none" stroke="var(--aw-accent)" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" />
      </svg>
      <div class="spark-foot">
        <span>min 57 · max 60</span>
        <b>60 fps</b>
      </div>
    </div>
  </div>

  <div class="card week-card">
    <div class="card-head">
      <h2>Last 7 days</h2>
      <span class="chip">hours / day</span>
    </div>
    <div class="bars" role="img" aria-label="Usage over the last 7 days, peaking at 7.5 hours on Saturday">
      {#each week as d (d.day)}
        <div class="col">
          <span class="hours">{d.hours.toFixed(1)}</span>
          <div class="bar-track">
            <i style={`height:${(d.hours / weekMax) * 100}%`}></i>
          </div>
          <span class="day">{d.day}</span>
        </div>
      {/each}
    </div>
  </div>

  <div class="card">
    <div class="card-head">
      <h2>Achievements</h2>
      <span class="chip">2 of 3 unlocked</span>
    </div>
    <div class="badges">
      {#each badges as b (b.name)}
        <div class="badge" class:locked={!b.unlocked}>
          <span class="medal" aria-hidden="true"><Icon name={b.icon} size={20} /></span>
          <div>
            <strong>{b.name}</strong>
            <p>{b.desc}</p>
          </div>
        </div>
      {/each}
    </div>
  </div>
</section>

<style>
  .route {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  .head h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.5px;
  }

  .head p {
    margin: 3px 0 0;
    font-size: 12.5px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
  }

  .card {
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    padding: 16px;
    min-width: 0;
  }

  h2 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.3px;
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
  }

  .tile {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .tile span {
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
  }

  .tile strong {
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.5px;
    font-variant-numeric: tabular-nums;
  }

  .split {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: 16px;
  }

  .gauges-card {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .gauges {
    display: flex;
    justify-content: space-around;
    gap: 8px;
    flex-wrap: wrap;
  }

  .gauge {
    position: relative;
    width: 88px;
    height: 88px;
    display: grid;
    place-items: center;
  }

  .gauge svg {
    position: absolute;
    inset: 0;
  }

  .gauge-val {
    display: flex;
    flex-direction: column;
    align-items: center;
    line-height: 1.15;
  }

  .gauge-val strong {
    font-size: 17px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .gauge-val span {
    font-size: 10.5px;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
  }

  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 10px;
  }

  .chip {
    font-size: 11px;
    font-weight: 500;
    padding: 3px 8px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-text) 7%, transparent);
    color: color-mix(in srgb, var(--aw-text) 60%, transparent);
    white-space: nowrap;
  }

  .spark-card {
    display: flex;
    flex-direction: column;
  }

  .spark {
    width: 100%;
    height: 92px;
    display: block;
  }

  .spark-foot {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-top: 6px;
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
    font-variant-numeric: tabular-nums;
  }

  .spark-foot b {
    color: var(--aw-text);
    font-weight: 600;
  }

  .bars {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 8px;
    height: 150px;
  }

  .col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    min-width: 0;
  }

  .hours {
    font-size: 10.5px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
    font-variant-numeric: tabular-nums;
  }

  .bar-track {
    flex: 1;
    width: 100%;
    max-width: 26px;
    display: flex;
    align-items: flex-end;
    border-radius: 8px;
    background: color-mix(in srgb, var(--aw-text) 6%, transparent);
    overflow: hidden;
  }

  .bar-track i {
    display: block;
    width: 100%;
    border-radius: 8px;
    background: var(--aw-accent);
  }

  .day {
    font-size: 11px;
    color: color-mix(in srgb, var(--aw-text) 60%, transparent);
  }

  .badges {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 12px;
  }

  .badge {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px;
    border-radius: 14px;
    background: color-mix(in srgb, var(--aw-text) 5%, transparent);
    min-width: 0;
  }

  .badge.locked {
    opacity: 0.5;
  }

  .medal {
    width: 40px;
    height: 40px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 12px;
    background: var(--aw-accent);
    color: #fff;
    box-shadow: 0 4px 10px color-mix(in srgb, var(--aw-accent) 35%, transparent), inset 0 1px 0 rgba(255, 255, 255, 0.35);
  }

  .badge.locked .medal {
    background: color-mix(in srgb, var(--aw-text) 22%, transparent);
    box-shadow: none;
  }

  .badge strong {
    display: block;
    font-size: 13px;
    font-weight: 600;
  }

  .badge p {
    margin: 2px 0 0;
    font-size: 11.5px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
    line-height: 1.35;
  }

  @media (max-width: 640px) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }

    .head h1 {
      font-size: 19px;
    }
  }
</style>
