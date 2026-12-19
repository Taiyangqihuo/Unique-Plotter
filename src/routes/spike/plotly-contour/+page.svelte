<script lang="ts">
  import { onMount } from 'svelte';
  import Plotly from 'plotly.js-dist-min';

  const plotly = Plotly as any;
  const n = 30;
  const x = Array.from({ length: n }, (_, i) => 800 + i * 180);
  const y = Array.from({ length: n }, (_, j) => 4 + j * 0.65);
  const z = Array.from({ length: n }, (_, j) =>
    Array.from({ length: n }, (_, i) => {
      const u = (i - 14.5) / 12;
      const v = (j - 14.5) / 10;
      return 115 - 12 * Math.exp(-(u * u + v * v)) + 8 * u + 4 * v;
    }),
  );

  const levels = [100, 10, 130];
  const arbitrary = [100, 104, 109, 115, 122, 130];
  const bands = [
    { lo: 90, hi: 100, color: '#440154' },
    { lo: 100, hi: 104, color: '#31688e' },
    { lo: 104, hi: 109, color: '#35b779' },
    { lo: 109, hi: 115, color: '#fde725' },
    { lo: 115, hi: 122, color: '#f8953f' },
    { lo: 122, hi: 140, color: '#b63679' },
  ];

  const baseLayout = {
    paper_bgcolor: '#ffffff',
    plot_bgcolor: '#ffffff',
    font: { family: 'Inter, sans-serif', size: 11, color: '#1f2937' },
    margin: { l: 60, r: 100, t: 42, b: 50 },
    xaxis: { title: 'Speed [rpm]', gridcolor: '#e5e7eb', zeroline: false },
    yaxis: { title: 'PME [bar]', gridcolor: '#e5e7eb', zeroline: false },
    hovermode: 'closest' as const,
    width: 720,
    height: 420,
  };

  function lineTrace(v: number) {
    return {
      type: 'contour',
      x,
      y,
      z,
      showscale: false,
      autocontour: false,
      contours: {
        type: 'constraint',
        operation: '=',
        value: v,
        coloring: 'lines',
        showlabels: true,
        labelfont: { size: 10, color: '#111111', shadow: 'auto' },
      },
      line: { color: '#2b2b2b', width: 1.6 },
      zorder: 10,
    };
  }

  function bandTraces(operation: '[]' | ']['): any[] {
    return bands.map((band, i) => ({
      type: 'contour',
      x,
      y,
      z,
      showscale: false,
      hoverinfo: 'skip',
      fillcolor: band.color,
      colorscale: [
        [0, band.color],
        [1, band.color],
      ],
      contours: {
        type: 'constraint',
        operation,
        value: [band.lo, band.hi],
        coloring: 'fill',
      },
      line: { width: 0 },
      zorder: i + 1,
    }));
  }

  function colorbar() {
    return {
      tickmode: 'array',
      tickvals: arbitrary,
      ticktext: arbitrary.map((v) => v.toFixed(0)),
      title: { text: 'BEFF [g/kWh]', side: 'right' },
      orientation: 'v',
      len: 0.9,
      thickness: 18,
      outlinewidth: 0,
      x: 1.02,
      xpad: 8,
      tickfont: { size: 10 },
    };
  }

  onMount(() => {
    plotly.newPlot(
      'spike-levels',
      [
        {
          type: 'contour',
          x,
          y,
          z,
          colorscale: [
            [0, '#440154'],
            [0.25, '#31688e'],
            [0.5, '#35b779'],
            [0.75, '#fde725'],
            [1, '#f8953f'],
          ],
          autocontour: false,
          contours: {
            type: 'levels',
            start: levels[0],
            end: levels[2],
            size: levels[1],
            coloring: 'fill',
            showlabels: true,
            labelfont: { size: 11, color: '#111111', shadow: 'auto' },
            labelformat: '.1f',
          },
          line: { width: 1, color: '#2b2b2b', smoothing: 0 },
          showscale: true,
          colorbar: {
            tickmode: 'array',
            tickvals: [100, 110, 120, 130],
            ticktext: ['100', '110', '120', '130'],
            title: { text: 'BEFF [g/kWh]', side: 'right' },
            orientation: 'v',
            len: 0.9,
            thickness: 18,
            outlinewidth: 0,
          },
        },
      ],
      { ...baseLayout, title: 'A · 等距 levels + fill + labels' },
    );

    plotly.newPlot(
      'spike-lines',
      arbitrary.map(lineTrace),
      { ...baseLayout, title: 'B · 非等距 constraint 线 + labels' },
    );

    const inside = bandTraces('[]');
    inside[0].showscale = true;
    inside[0].colorbar = colorbar();
    plotly.newPlot('spike-band-inside', inside, {
      ...baseLayout,
      title: 'C · band 填色 operation: []',
    });

    const outside = bandTraces('][');
    outside[0].showscale = true;
    outside[0].colorbar = colorbar();
    plotly.newPlot('spike-band-outside', outside, {
      ...baseLayout,
      title: 'D · band 填色 operation: ][',
    });
  });
</script>

<svelte:head>
  <title>Plotly contour 能力验证</title>
</svelte:head>

<main class="min-h-screen bg-muted/20 p-6">
  <div class="mx-auto max-w-[1600px] space-y-6">
    <header class="rounded-xl border border-border bg-background p-5">
      <h1 class="text-lg font-semibold">Plotly contour 能力验证</h1>
      <p class="mt-1 text-sm text-muted-foreground">
        使用 Plotly 原生 contour `contours.value` 与 colorbar。
      </p>
    </header>

    <div class="grid gap-6 xl:grid-cols-2">
      <section class="rounded-xl border border-border bg-background p-4">
        <div id="spike-levels" data-plot="levels"></div>
      </section>
      <section class="rounded-xl border border-border bg-background p-4">
        <div id="spike-lines" data-plot="lines"></div>
      </section>
      <section class="rounded-xl border border-border bg-background p-4">
        <div id="spike-band-inside" data-plot="band-inside"></div>
      </section>
      <section class="rounded-xl border border-border bg-background p-4">
        <div id="spike-band-outside" data-plot="band-outside"></div>
      </section>
    </div>
  </div>
</main>
