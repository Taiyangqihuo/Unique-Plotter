import { expect, test } from '@playwright/test';

test('manual contour level insert/change/delete works from automatic mode', async ({ page }) => {
  await page.addInitScript(() => {
    const grid = {
      x: [100, 200],
      y: [10, 20],
      z: [280, 290, 300, 310],
      nx: 2,
      ny: 2,
    };
    const hull: Array<[number, number]> = [
      [100, 10],
      [200, 10],
      [200, 20],
      [100, 20],
      [100, 10],
    ];
    const dataset = {
      id: 'ds_levels',
      sourceName: 'levels-demo.csv',
      points: [
        { x: 100, y: 10, z: 280, wotMark: null, label: null },
        { x: 200, y: 10, z: 290, wotMark: null, label: null },
        { x: 200, y: 20, z: 300, wotMark: null, label: null },
        { x: 100, y: 20, z: 310, wotMark: null, label: null },
      ],
      xName: 'X',
      xUnit: '',
      yName: 'Y',
      yUnit: '',
      zName: 'Z',
      zUnit: '',
      extent: { xmin: 100, xmax: 200, ymin: 10, ymax: 20, zmin: 280, zmax: 310 },
    };
    const resolveLevels = (req: any) => {
      const parts = String(req.levelExpression ?? '')
        .split(',')
        .map((value) => Number(value.trim()))
        .filter((value) => Number.isFinite(value));
      if (req.autoMode !== 'manual') return [280, 290, 300];
      if (parts.length === 3 && parts[1] <= parts[2]) {
        const out: number[] = [];
        for (let value = parts[0]; value <= parts[2] + 1e-9 && out.length < 100; value += parts[1]) {
          out.push(Number(value.toPrecision(10)));
        }
        return out;
      }
      return [...new Set(parts)].sort((a, b) => a - b);
    };
    const payload = (levels: number[], palette: string, reverse: boolean) => {
      const zmin = 280;
      const zmax = 310;
      const palettes: Record<string, string[]> = {
        viridis: [
          '#440154', '#482878', '#3e4a89', '#31688e', '#26828e', '#1f9e89', '#35b779',
          '#a2d926', '#fde725', '#f8953f', '#b63679',
        ],
        turbo: [
          '#30123b', '#3b4cc0', '#3d8bfd', '#46b8f3', '#60d3c1', '#a2e45b', '#e9d502',
          '#fb8019', '#b40426', '#fde725', '#7a0403',
        ],
      };
      const stops = palettes[palette] ?? palettes.viridis;
      const internal = levels.filter((level) => level > zmin && level < zmax);
      const boundaries = [zmin, ...internal, zmax];
      const bandCount = internal.length + 1;
      const colors = Array.from({ length: bandCount }, (_, i) =>
        stops[Math.round((i * (stops.length - 1)) / Math.max(1, bandCount - 1))],
      );
      if (reverse) colors.reverse();
      const bands = Array.from({ length: bandCount }, (_, i) => ({
        lo: boundaries[i],
        hi: boundaries[i + 1],
        color: colors[i],
      }));
      const colorscale: Array<[number, string]> = [[0, bands[0].color]];
      for (let i = 0; i < bands.length - 1; i += 1) {
        const t = (bands[i].hi - zmin) / (zmax - zmin);
        colorscale.push([Math.max(0, t - 1e-6), bands[i].color]);
        colorscale.push([Math.min(1, t + 1e-6), bands[i + 1].color]);
      }
      colorscale.push([1, bands[bands.length - 1].color]);
      return {
        grid,
        hull,
        levels,
        bands,
        colorscale,
        paletteNames: ['viridis', 'turbo'],
        fillEnabled: true,
        showColorLegend: true,
        reverse,
        labelShadow: false,
        labelFormat: '.1f',
        line: { color: '#2b2b2b', width: 1, smoothing: 0 },
        wotLine: [],
        wotLabels: [],
        zmin,
        zmax,
        xName: 'X',
        xUnit: '',
        yName: 'Y',
        yUnit: '',
        zName: 'Z',
        zUnit: '',
      };
    };

    (window as any).__lastBuild = null;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/levels-demo.csv';
          case 'preview_file':
            return ['x,y,z', '100,10,280'];
          case 'import_map':
            return dataset;
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'build_map': {
            (window as any).__lastBuild = args.request;
            const built = payload(
              resolveLevels(args.request),
              args.request.palette,
              Boolean(args.request.reverse),
            );
            (window as any).__lastBands = built.bands;
            return built;
          }
          case 'list_colormaps':
            return {};
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuild?.autoMode))
    .toBe('standard');

  const expression = page.locator('#level-expression');
  const draft = page.getByLabel('等值线草稿数值');
  const insert = page.getByRole('button', { name: 'Insert', exact: true });
  const change = page.getByRole('button', { name: 'Change', exact: true });
  const remove = page.getByRole('button', { name: 'Delete', exact: true });
  const colorbarState = () =>
    page.evaluate(() => {
      const gd = document.querySelector('.js-plotly-plot') as any;
      const traces = (gd?.data ?? []) as any[];
      const fillContours = traces.filter(
        (trace) =>
          trace.type === 'contour' &&
          (typeof trace.fillcolor === 'string' || Array.isArray(trace.colorscale)),
      );
      const carrier = traces.find(
        (trace) => trace.type === 'scatter' && trace.marker?.showscale,
      );
      const stopColors = [...document.querySelectorAll('linearGradient stop')].map(
        (stop) => stop.getAttribute('stop-color') ?? '',
      );
      const mapColors = new Set<string>();
      for (const trace of fillContours) {
        if (typeof trace.fillcolor === 'string') mapColors.add(trace.fillcolor);
        if (Array.isArray(trace.colorscale)) {
          for (const entry of trace.colorscale) {
            if (entry?.[1]) mapColors.add(String(entry[1]));
          }
        }
      }
      return {
        fillTraceCount: fillContours.length,
        mapColorCount: mapColors.size,
        tickvals: carrier?.marker?.colorbar?.tickvals,
        colorbarColorCount: new Set(stopColors).size,
        gradientStops: stopColors.length,
        colorbarCount: document.querySelectorAll('.colorbar').length,
      };
    });

  await expect(expression).toBeEnabled();
  await expect(insert).toBeDisabled();
  await expect(change).toBeDisabled();
  await expect(remove).toBeDisabled();
  await expect
    .poll(colorbarState)
    .toEqual({
      fillTraceCount: 1,
      mapColorCount: 3,
      tickvals: [290, 300],
      colorbarColorCount: 3,
      gradientStops: 6,
      colorbarCount: 1,
    });

  await draft.fill('305');
  await expect(insert).toBeEnabled();
  await insert.click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const req = (window as any).__lastBuild;
        return { autoMode: req?.autoMode, expression: req?.levelExpression };
      }),
    )
    .toEqual({ autoMode: 'manual', expression: '280,290,300,305' });
  const inserted = page.getByRole('button', { name: /305\.0/ }).first();
  await expect(inserted).toBeVisible();
  await expect
    .poll(colorbarState)
    .toEqual({
      fillTraceCount: 4,
      mapColorCount: 4,
      tickvals: [290, 300, 305],
      colorbarColorCount: 4,
      gradientStops: 8,
      colorbarCount: 1,
    });

  await inserted.click();
  await expect(draft).toHaveValue('305');
  await draft.fill('310');
  await expect(change).toBeEnabled();
  await change.click();
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuild?.levelExpression))
    .toBe('280,290,300,310');
  await expect(page.getByRole('button', { name: /305\.0/ })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /310\.0/ }).first()).toBeVisible();

  await expect(remove).toBeEnabled();
  await remove.click();
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuild?.levelExpression))
    .toBe('280,290,300');
  await expect(page.getByRole('button', { name: /310\.0/ })).toHaveCount(0);

  await expression.fill('282.5,295');
  await expect
    .poll(() =>
      page.evaluate(() => {
        const req = (window as any).__lastBuild;
        return { autoMode: req?.autoMode, expression: req?.levelExpression };
      }),
    )
    .toEqual({ autoMode: 'manual', expression: '282.5,295' });

  const renderState = () =>
    page.evaluate(() => {
      const gd = document.querySelector('.js-plotly-plot') as any;
      const traces = (gd?.data ?? []) as any[];
      const fillContours = traces.filter(
        (trace) =>
          trace.type === 'contour' &&
          (typeof trace.fillcolor === 'string' || Array.isArray(trace.colorscale)),
      );
      let bandColors: string[] = [];
      if (fillContours.length === 1 && Array.isArray(fillContours[0].colorscale)) {
        bandColors = fillContours[0].colorscale.map((entry: any) => String(entry[1]));
      } else {
        const thresholds = traces
          .filter((trace) => trace.type === 'contour' && trace.contours?.operation === '>')
          .sort((a, b) => a.contours.value - b.contours.value)
          .map((trace) => trace.fillcolor);
        const base = traces.find(
          (trace) => trace.type === 'contour' && trace.contours?.operation === '<',
        )?.fillcolor;
        bandColors = [...thresholds, base].filter(Boolean);
      }
      const stops = [...document.querySelectorAll('linearGradient stop')];
      return {
        bandColors,
        gradientStops: stops.length,
        gradientFirst: stops[0]?.getAttribute('stop-color') ?? '',
      };
    });

  await page.getByRole('button', { name: '颜色', exact: true }).click();
  await page.locator('#palette').selectOption('turbo');
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuild?.palette))
    .toBe('turbo');
  await expect
    .poll(renderState)
    .toEqual({
      bandColors: ['#30123b', '#a2e45b', '#7a0403'],
      gradientStops: 6,
      gradientFirst: 'rgb(48, 18, 59)',
    });

  await page.getByLabel('反转色阶（Reverse）').check();
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuild?.reverse))
    .toBe(true);
  await expect
    .poll(renderState)
    .toEqual({
      bandColors: ['#7a0403', '#a2e45b', '#30123b'],
      gradientStops: 6,
      gradientFirst: 'rgb(122, 4, 3)',
    });
});
