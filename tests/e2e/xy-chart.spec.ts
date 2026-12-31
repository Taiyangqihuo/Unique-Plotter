import { expect, test } from '@playwright/test';

test('xy workspace plots dual axes and reports limit exceedances', async ({ page }) => {
  await page.addInitScript(() => {
    const xs = Array.from({ length: 30 }, (_, i) => 1000 + i * 160);
    const ys = Array.from({ length: 30 }, (_, j) => 20 + j * 3.5);
    const z: number[] = [];
    for (let row = 0; row < 30; row += 1) {
      for (let col = 0; col < 30; col += 1) {
        z.push(260 + col * 2 + Math.sin(row / 3) * 8);
      }
    }
    const grid = { x: xs, y: ys, z, nx: 30, ny: 30 };
    const hull: Array<[number, number]> = [
      [1000, 20],
      [5400, 20],
      [5400, 120],
      [1000, 120],
    ];
    const dataset = {
      id: 'ds_xy',
      sourceName: '通用工程测试数据.csv',
      points: [
        { x: 1000, y: 45, z: 330, wotMark: 'start', label: 'A' },
        { x: 1600, y: 78, z: 296, wotMark: null, label: null },
        { x: 2200, y: 96, z: 268, wotMark: null, label: null },
        { x: 3000, y: 108, z: 252, wotMark: null, label: null },
        { x: 3800, y: 112, z: 258, wotMark: null, label: null },
        { x: 4600, y: 108, z: 278, wotMark: null, label: null },
        { x: 5400, y: 96, z: 306, wotMark: 'end', label: 'B' },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 5400, ymin: 20, ymax: 120, zmin: 252, zmax: 330 },
    };
    const wot = {
      name: 'WOT',
      x: [1000, 2200, 3800, 5400],
      y: [45, 95, 112, 90],
      labels: [null, null, null, null],
    };
    const levels = [255, 270, 285, 300, 315, 330];
    const colors = ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725'];
    const payload = {
      grid,
      hull,
      levels,
      bands: levels.concat([345]).map((hi, i, all) => ({
        lo: i === 0 ? 245 : all[i - 1],
        hi,
        color: colors[i % colors.length],
      })),
      colorscale: [
        [0, colors[0]],
        [1, colors[colors.length - 1]],
      ],
      paletteNames: ['viridis'],
      fillEnabled: true,
      showColorLegend: true,
      reverse: false,
      labelShadow: false,
      labelFormat: '.0f',
      line: { color: '#2b2b2b', width: 1, smoothing: 0 },
      wotLine: wot.x.map((x, i) => [x, wot.y[i]]),
      wotLabels: [null, null, null, null],
      zmin: 252,
      zmax: 340,
      xName: dataset.xName,
      xUnit: dataset.xUnit,
      yName: dataset.yName,
      yUnit: dataset.yUnit,
      zName: dataset.zName,
      zUnit: dataset.zUnit,
    };

    (window as any).__calls = [];
    (window as any).__lastLimit = null;
    (window as any).__lastSmooth = null;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        (window as any).__calls.push(cmd);
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/engineering.csv';
          case 'preview_file':
            return ['转速,扭矩,比油耗', '1000,45,330'];
          case 'import_map':
            return dataset;
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map':
            return payload;
          case 'build_wot':
            return wot;
          case 'list_colormaps':
            return {};
          case 'smooth_series': {
            (window as any).__lastSmooth = args;
            return {
              name: `${args.series.name} · 平滑`,
              x: args.series.x,
              y: args.series.y.map((value: number) => value + 1),
              labels: args.series.x.map(() => null),
            };
          }
          case 'analyze_limit': {
            (window as any).__lastLimit = args;
            const threshold = Number(args.threshold);
            return {
              direction: args.direction,
              threshold,
              seriesName: args.series.name,
              count: 2,
              intervals: [
                {
                  startX: 2300,
                  endX: 3500,
                  duration: 1200,
                  peakX: 2900,
                  peakY: threshold + 8.5,
                  maxExcess: 8.5,
                },
                {
                  startX: 4700,
                  endX: 5100,
                  duration: 400,
                  peakX: 4900,
                  peakY: threshold + 3.2,
                  maxExcess: 3.2,
                },
              ],
              intervalsTruncated: false,
              totalSpan: 1600,
              xSpan: 4400,
              coverage: 1600 / 4400,
              maxExcess: 8.5,
              minY: 252,
              maxY: 330,
              overPoints: 4,
            };
          }
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();
  await page.getByRole('button', { name: '导入数据' }).click();
  await expect(page.getByRole('heading', { name: '导入三列散点' })).toBeVisible();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot:visible').first()).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText('导入数据并生成网格后显示等值线或曲面图')).toHaveCount(0);
  await page.waitForTimeout(500);

  await page.getByRole('button', { name: '二维 XY 图' }).click();
  await expect(page.getByRole('heading', { name: '二维 XY 图表', exact: true })).toBeVisible();
  await expect(page.locator('.js-plotly-plot:visible')).toHaveCount(1);
  await expect
    .poll(() =>
      page.evaluate(() => {
        const gd = [...document.querySelectorAll('.js-plotly-plot')].find((el) => (el as HTMLElement).offsetParent !== null) as any;
        return gd?.data?.length ?? 0;
      }),
    )
    .toBe(2);
  const defaultTraces = await page.evaluate(() => {
    const gd = [...document.querySelectorAll('.js-plotly-plot')].find((el) => (el as HTMLElement).offsetParent !== null) as any;
    return {
      primary: gd.data[0]?.y ?? [],
      secondaryAxis: gd.data[1]?.yaxis ?? '',
    };
  });
  expect(defaultTraces.primary).toEqual([330, 296, 268, 252, 258, 278, 306]);
  expect(defaultTraces.secondaryAxis).toBe('y2');
  const defaults = await page.evaluate(() => {
    const xyAside = [...document.querySelectorAll('aside')].find(
      (el) => (el as HTMLElement).offsetParent !== null && el.textContent?.includes('二维 XY 图表配置'),
    );
    const selects = [...(xyAside?.querySelectorAll('select') ?? [])] as HTMLSelectElement[];
    return {
      primary: selects[0]?.value ?? '',
      secondary: selects[1]?.value ?? '',
    };
  });
  expect(defaults.primary).toBe('raw:xz');
  expect(defaults.secondary).toBe('wot');

  await page.locator('#xy-threshold').fill('280');
  await page.getByRole('button', { name: '分析越限' }).click();
  await expect(page.getByText('越限摘要')).toBeVisible();
  await expect.poll(() => page.evaluate(() => (window as any).__lastLimit?.threshold)).toBe(280);
  const lastLimit = await page.evaluate(() => (window as any).__lastLimit);
  expect(lastLimit.direction).toBe('above');
  expect(lastLimit.series.name).toBe('X → Z 原始通道');
  await expect(page.getByText('2,300 → 3,500')).toBeVisible();
  await expect(page.getByText('跨度 1,200')).toBeVisible();
  const calls = await page.evaluate(() => (window as any).__calls as string[]);
  expect(calls.filter((cmd) => cmd === 'analyze_limit').length).toBe(1);
  await expect(page).toHaveScreenshot('e2e-xy-limit.png', {
    maxDiffPixelRatio: 0.02,
  });

  await page.locator('#xy-smooth-method').selectOption('movingAverage');
  await page.locator('#xy-smooth-window').fill('4');
  await page.getByRole('button', { name: '应用平滑' }).click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const args = (window as any).__lastSmooth;
        return args ? [args.method, args.window, args.polyorder] : null;
      }),
    )
    .toEqual(['movingAverage', 4, 0]);
  await expect
    .poll(() =>
      page.evaluate(() => ([...document.querySelectorAll('.js-plotly-plot')].find((el) => (el as HTMLElement).offsetParent !== null) as any)?.data?.length ?? 0),
    )
    .toBe(3);
  const smoothTrace = await page.evaluate(() => {
    const gd = [...document.querySelectorAll('.js-plotly-plot')].find((el) => (el as HTMLElement).offsetParent !== null) as any;
    const trace = gd?.data?.[2];
    return { name: trace?.name ?? '', dash: trace?.line?.dash ?? '' };
  });
  expect(smoothTrace.name).toContain('移动平均');
  expect(smoothTrace.dash).toBe('dash');
  await expect(page).toHaveScreenshot('e2e-xy-smooth.png', {
    maxDiffPixelRatio: 0.02,
  });

  await page.getByRole('button', { name: '清除', exact: true }).click();
  await expect
    .poll(() =>
      page.evaluate(() => ([...document.querySelectorAll('.js-plotly-plot')].find((el) => (el as HTMLElement).offsetParent !== null) as any)?.data?.length ?? 0),
    )
    .toBe(2);

  const xyPlotNodeSaved = await page.evaluate(() => {
    const plot = [...document.querySelectorAll('.js-plotly-plot')].find(
      (el) => (el as HTMLElement).offsetParent !== null,
    );
    (window as any).__xyPlotNode = plot;
    return Boolean(plot);
  });
  expect(xyPlotNodeSaved).toBe(true);

  await page.getByRole('button', { name: '等值线图' }).click();
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();
  await expect(page.getByRole('heading', { name: '二维 XY 图表', exact: true })).toBeHidden();
  await page.getByRole('button', { name: '二维 XY 图' }).click();
  await expect(page.getByRole('heading', { name: '二维 XY 图表', exact: true })).toBeVisible();
  const xyPlotNodeStable = await page.evaluate(() => {
    const plot = [...document.querySelectorAll('.js-plotly-plot')].find(
      (el) => (el as HTMLElement).offsetParent !== null,
    );
    return plot === (window as any).__xyPlotNode;
  });
  expect(xyPlotNodeStable).toBe(true);
  await page.getByRole('button', { name: '等值线图' }).click();
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();
});
