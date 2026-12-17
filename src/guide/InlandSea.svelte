<script lang="ts">
  // 夕方の瀬戸内。フェリーの動きと水面の反射も操作デモの再生位置に合わせる。
  let { t = 0 }: { t?: number } = $props();
  const id = $props.id();
  const water = Array.from({ length: 92 }, (_, i) => ({
    x: (i * 97 + 41 * (i % 5)) % 559 - 10,
    y: 144 + (i * 43) % 108,
    length: (i * 7) % 18 + 3,
  }));
</script>

<svg class="coast" viewBox="0 0 540 248" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
  <defs>
    <linearGradient id="{id}-air" x2="0" y2="1">
      <stop stop-color="var(--sky)" />
      <stop offset=".6" stop-color="var(--horizon)" />
      <stop offset="1" stop-color="var(--glow)" />
    </linearGradient>
    <linearGradient id="{id}-sea" x2="0" y2="1">
      <stop stop-color="var(--foam)" />
      <stop offset=".58" stop-color="var(--sea)" />
      <stop offset="1" stop-color="var(--deep)" />
    </linearGradient>
    <radialGradient id="{id}-light">
      <stop stop-color="var(--glow)" stop-opacity=".99" />
      <stop offset="1" stop-color="var(--glow)" stop-opacity="0" />
    </radialGradient>
    <linearGradient id="{id}-path" x2="0" y2="1">
      <stop stop-color="var(--glow)" stop-opacity=".86" />
      <stop offset="1" stop-color="var(--glow)" stop-opacity="0" />
    </linearGradient>
  </defs>
  <rect width="540" height="158" fill="url(#{id}-air)" />
  <ellipse cx="449" cy="100" rx="164" ry="124" fill="url(#{id}-light)" />
  <circle cx="491" cy="46" r="20" fill="var(--sun)" />
  <g fill="var(--cloud)" opacity=".58" transform="translate({t * 1.4}, 0)">
    <path d="M-5 32c22 0 19-8 49-5 11-1 24-6 42-5 25 2 29 6 41 6 27-2 30 3 59 4-30 3-116-1-149 2H-5zM271 43c37-1 49-7 67-5 17 1 20 3 42 4-43 3-76 1-109 1Z"/>
    <path d="M390 67c30-1 43-4 55-3 18 1 38-1 59-1 29-5 37-4 60-1v6Z"/>
    <path d="M37 72c33-7 62-2 72-3 40-2 55-1 89 3Z"/>
  </g>
  <g fill="none" stroke="var(--bird)" stroke-width="1.1" stroke-linecap="round" transform="translate({-t}, {-1.2*Math.sin(t)})">
    <path d="M360 28q3-1 5 1 1-2.5 5-3m7 5q2 0 3.5 1.6 1-2.4 3.5-2.6M37 52q3-1 5 1 1-2.5 5-3" />
  </g>
  <path fill="var(--far)" d="M0 71 25 79 40 78Q52 81 63 90L82 94Q108 88 128 98L153 94Q190 71 207 82L226 85Q270 61 302 87L334 109Q350 102 364 102L382 95Q398 93 423 113L448 117Q470 94 484 98L502 89Q516 78 540 74V154H0Z"/>
  <path fill="var(--mid)" d="M0 99Q23 92 48 106L66 114 93 120Q130 104 168 122L217 129Q251 98 271 102L307 114Q329 114 357 126L374 130Q393 114 411 118L451 132Q481 123 500 107L518 103 540 94V157H0Z"/>
  <path fill="var(--near)" d="M0 116Q16 112 32 122L46 125 68 136 104 140 218 139Q258 136 290 139L345 142Q359 131 373 133L411 138 429 144 472 142Q501 131 512 123L531 120 540 116V150H0Z"/>
  <rect y="144" width="540" height="108" fill="url(#{id}-sea)" />
  <path d="M425 144h55l45 104H367Z" fill="url(#{id}-path)" opacity=".6"/>
  <g fill="none" stroke="var(--horizon)" stroke-linecap="round">
    {#each water as line, i}
      <path d="M{line.x} {line.y}h{line.length}" stroke-width={i % 3 ? .7 : 1.4} opacity={.16 + (i%5)/13} />
    {/each}
  </g>
  <g fill="none" stroke="var(--cloud)" opacity=".8" stroke-linecap="round">
    {#each [16, 8, 13, 22, 9, 28, 19, 12, 24, 17, 32] as length, i}
      <path d="M{455 - length / 2 + Math.sin(t * 1.5 + i * 4) * 5} {145 + i*i * .53}h{length}" stroke-width={.9+i/13} />
    {/each}
  </g>
  <path fill="var(--near)" d="M0 133q19 2 37 14l30 3 33 12H0Zm540-14q-14 8-23 19l-14 3-20 7-5 6h62Z"/>
  <g transform="translate({476 - t*5} {176+Math.sin(t*2)*.5})">
    <path d="M30 4h28m-23 2h42M22 8h27" stroke="var(--cloud)" opacity=".65"/>
    <path d="M-3 0h42l-3 5H2Z" fill="var(--ship)" />
    <path d="M4-5h29v5H0zm5-5h19v5H9z" fill="#fff6df" />
    <path d="M10-7h17M5-2h26" stroke="#395979" stroke-width="1.5" stroke-dasharray="2 1.5"/>
    <path d="M17-10v-6m-3 3h6" stroke="#37516e" stroke-width=".8"/>
    <rect x="23" y="-13" width="4.5" height="3" fill="#d15c4c" />
    <path d="M5 8h29m-22 3h16" stroke="var(--ship)" opacity=".35" />
  </g>
  <path fill="var(--land)" d="M0 154q24 5 38 17 26-2 32 5l28 5 16 13 48 8 21 10 37 5 39 31H0Zm540 39-19 5-16 13-12-1-12 6-29 3-8 6-36 9-32 14h164Z"/>
  <g fill="var(--coast)">
    <path d="M0 186q18 3 33 9l29 3 11 10 48 7 53 23 42 10H0Zm540 25q-30 2-45 17l-36 7-19 13h100Z" />
    <path d="M24 199v-19h6v19zm8 0v-15h3v15zm9 0v-20l8-4 9 4v22h-4v-19H45v17zm20 7v-16h4v16zM510 232v-17h4v17zm10 0v-23h3v23z" />
  </g>
  <path d="M-4 207q48-6 83 13t100 36H-4Zm546 21q-20 1-47 19h47Z" fill="var(--front)"/>
</svg>

<style>
  .coast {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    --sky: #b6d7ee;
    --horizon: #ffe5cd;
    --glow: #ffce98;
    --sun: #fa795b;
    --cloud: #fff5e3;
    --bird: #606f89;
    --far: #c3c3d7;
    --mid: #96aaca;
    --near: #718eba;
    --sea: #83b7cf;
    --deep: #468aaf;
    --foam: #eadcd0;
    --ship: #304f7a;
    --land: #4c77a2;
    --coast: #345983;
    --front: #234572;
  }
  @media (prefers-color-scheme: dark) {
    .coast {
      --sky: #282b56;
      --horizon: #d097ac;
      --glow: #f6a078;
      --sun: #ffdcaa;
      --cloud: #f3ccbc;
      --bird: #443354;
      --far: #807fa1;
      --mid: #5a638e;
      --near: #3d4d79;
      --sea: #476392;
      --deep: #273659;
      --foam: #a196b3;
      --ship: #1e264c;
      --land: #253965;
      --coast: #17284d;
      --front: #142041;
    }
  }
</style>
