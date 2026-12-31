import { expect, test } from '@playwright/test';

test('overlays manual curves and generated equal-power lines on the map', async ({ page }) => {
  await page.addInitScript(() => {
    const xs = [1000, 2000, 3000, 4000, 5000, 6000];
    const ys = [20, 40, 60, 80, 100, 120];
    const grid = {
      x: xs,
      y: ys,
      z: ys.flatMap((y, row) => xs.map((_, col) => 280 + col * 8 + row * 3)),
      nx: xs.length,
      ny: ys.length,
    };
    const hull: Array<[number, number]> = [
      [1000, 20],
      [6000, 20],
      [6000, 120],
      [1000, 120],
      [1000, 20],
    ];
    const dataset = {
      id: 'ds_curve_overlay',
      sourceName: 'curve-overlay-demo.csv',
      points: [
        { x: 1000, y: 20, z: 280, wotMark: null, label: null },
        { x: 6000, y: 20, z: 320, wotMark: null, label: null },
        { x: 6000, y: 120, z: 335, wotMark: null, label: null },
        { x: 1000, y: 120, z: 295, wotMark: null, label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 6000, ymin: 20, ymax: 120, zmin: 280, zmax: 335 },
    };
    const payload = {
      grid,
      hull,
      levels: [280, 290, 300, 310, 320, 330],
      bands: [
        { lo: 280, hi: 290, color: '#440154' },
        { lo: 290, hi: 300, color: '#31688e' },
        { lo: 300, hi: 310, color: '#35b779' },
        { lo: 310, hi: 320, color: '#fde725' },
        { lo: 320, hi: 330, color: '#f8953f' },
        { lo: 330, hi: 335, color: '#b63679' },
      ],
      colorscale: [
        [0, '#440154'],
        [1, '#b63679'],
      ],
      paletteNames: ['viridis'],
      fillEnabled: true,
      showColorLegend: true,
      reverse: false,
      labelShadow: false,
      labelFormat: '.1f',
      line: { color: '#2b2b2b', width: 1, smoothing: 0 },
      wotLine: [],
      wotLabels: [],
      zmin: 280,
      zmax: 335,
      xName: dataset.xName,
      xUnit: dataset.xUnit,
      yName: dataset.yName,
      yUnit: dataset.yUnit,
      zName: dataset.zName,
      zUnit: dataset.zUnit,
    };

    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/curve-overlay-demo.csv';
          case 'preview_file':
            return ['x,y,z', '1000,20,280'];
          case 'import_map':
            return dataset;
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map':
            return payload;
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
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

  await page.getByRole('button', { name: /曲线叠加/ }).click();
  const dialog = page.getByRole('dialog', { name: '自定义曲线叠加' });
  await expect(dialog).toBeVisible();

  await dialog.locator('#curve-name').fill('自定义边界');
  await dialog.locator('#curve-text').fill('x,y,label\n1000,30,起点\n3000,70,中部\n5000,40,终点');
  await expect(dialog.getByText(/已解析\s*3\s*个点/)).toBeVisible();
  await dialog.getByRole('button', { name: '添加到叠加列表' }).click();
  await expect(dialog.getByText('已添加曲线（1）')).toBeVisible();
  await expect(dialog.getByText('3 点 · solid · 带标记')).toBeVisible();

  await dialog.locator('#power-values').fill('10,20,60,200');
  await dialog.getByRole('button', { name: '生成等功率线' }).click();
  await expect(
    dialog.getByText('已生成 3 条等功率线，1 个功率超出当前图幅已跳过'),
  ).toBeVisible();
  await expect(dialog.getByText('已添加曲线（4）')).toBeVisible();
  await expect(dialog.getByText('等功率 10 kW')).toBeVisible();
  await expect(dialog.getByText('等功率 20 kW')).toBeVisible();
  await expect(dialog.getByText('等功率 60 kW')).toBeVisible();
  await expect(dialog.getByText('等功率 200 kW')).toHaveCount(0);

  await dialog.getByRole('button', { name: '完成' }).click();
  await expect(dialog).toHaveCount(0);

  type CurveTrace = {
    name: string;
    x: number[];
    y: number[];
    mode: string;
    dash?: string;
    width?: number;
    color?: string;
    text?: string[];
  };
  const curveTraces = (): Promise<CurveTrace[]> =>
    page.evaluate(
      () =>
        ((document.querySelector('.js-plotly-plot') as any)?.data ?? [])
          .filter(
            (trace: any) =>
              trace.type === 'scatter' &&
              (trace.name === '自定义边界' || String(trace.name ?? '').startsWith('等功率 ')),
          )
          .map((trace: any) => ({
            name: trace.name,
            x: trace.x,
            y: trace.y,
            mode: trace.mode,
            dash: trace.line?.dash,
            width: trace.line?.width,
            color: trace.line?.color,
            text: trace.text,
          })),
    ) as Promise<CurveTrace[]>;

  await expect.poll(async () => (await curveTraces()).length).toBe(4);
  const traces = await curveTraces();
  const custom = traces.find((trace) => trace.name === '自定义边界');
  expect(custom?.x).toEqual([1000, 3000, 5000]);
  expect(custom?.y).toEqual([30, 70, 40]);
  expect(custom?.mode).toBe('lines+markers');
  expect(custom?.dash).toBe('solid');
  expect(custom?.width).toBe(2);
  expect(custom?.text?.[0]).toBe('自定义边界 · 起点');

  const p10 = traces.find((trace) => trace.name === '等功率 10 kW');
  const p20 = traces.find((trace) => trace.name === '等功率 20 kW');
  const p60 = traces.find((trace) => trace.name === '等功率 60 kW');
  expect(p10?.x.length).toBe(64);
  expect(p10?.x[0]).toBeCloseTo(1000, 4);
  expect(p10?.y[0]).toBeCloseTo(95.5, 4);
  expect(p10?.x.at(-1)).toBeCloseTo(4775, 4);
  expect(p10?.y.at(-1)).toBeCloseTo(20, 4);
  expect(p20?.x[0]).toBeCloseTo(1591.666667, 4);
  expect(p20?.y[0]).toBeCloseTo(120, 4);
  expect(p20?.x.at(-1)).toBeCloseTo(6000, 4);
  expect(p20?.y.at(-1)).toBeCloseTo(31.833333, 4);
  expect(p60?.x[0]).toBeCloseTo(4775, 4);
  expect(p60?.y[0]).toBeCloseTo(120, 4);
  expect(p60?.x.at(-1)).toBeCloseTo(6000, 4);
  expect(p60?.y.at(-1)).toBeCloseTo(95.5, 4);
  expect(p10?.mode).toBe('lines');
  expect(p10?.dash).toBe('dash');
  expect(p10?.width).toBe(1.5);

  const showCurves = page.getByRole('checkbox', { name: '显示自定义曲线叠加' });
  await expect(showCurves).toBeChecked();
  await showCurves.uncheck();
  await expect.poll(async () => (await curveTraces()).length).toBe(0);
  await showCurves.check();
  await expect.poll(async () => (await curveTraces()).length).toBe(4);

  await page.getByRole('button', { name: /曲线叠加/ }).click();
  await expect(dialog).toBeVisible();
  await dialog.getByRole('button', { name: '载入曲线 自定义边界' }).click();
  await expect(dialog.getByRole('button', { name: '更新曲线' })).toBeVisible();
  await dialog
    .locator('#curve-text')
    .fill('1000,25,A\n2500,60,B\n4000,45,C\n5500,35,D');
  await dialog.getByRole('button', { name: '更新曲线' }).click();
  await expect(dialog.getByText('4 点 · solid · 带标记')).toBeVisible();
  await dialog.getByRole('button', { name: '删除曲线 等功率 10 kW' }).click();
  await expect(dialog.getByText('已添加曲线（3）')).toBeVisible();
  await dialog.getByRole('button', { name: '完成' }).click();

  await expect.poll(async () => (await curveTraces()).length).toBe(3);
  const updated = await curveTraces();
  const edited = updated.find((trace) => trace.name === '自定义边界');
  expect(edited?.x).toEqual([1000, 2500, 4000, 5500]);
  expect(edited?.y).toEqual([25, 60, 45, 35]);
  expect(updated.some((trace) => trace.name === '等功率 10 kW')).toBe(false);
});

