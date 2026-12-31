import { expect, test } from '@playwright/test';

test('quick start/step/end range drives equal-power lines and optimal curve', async ({ page }) => {
  await page.addInitScript(() => {
    const xs = [1000, 2000, 3000, 4000, 5000, 6000];
    const ys = [20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120];
    const grid = {
      x: xs,
      y: ys,
      z: ys.flatMap((y, row) => xs.map((_, col) => 300 - col * 2 - row)),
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
      id: 'ds_power_range',
      sourceName: 'power-range-demo.csv',
      points: [
        { x: 1000, y: 20, z: 300, wotMark: null, label: null },
        { x: 6000, y: 120, z: 280, wotMark: null, label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 6000, ymin: 20, ymax: 120, zmin: 280, zmax: 300 },
    };
    const payload = {
      grid,
      hull,
      levels: [280, 290, 300],
      bands: [
        { lo: 280, hi: 290, color: '#440154' },
        { lo: 290, hi: 300, color: '#31688e' },
      ],
      colorscale: [
        [0, '#440154'],
        [1, '#31688e'],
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
      zmax: 300,
      xName: dataset.xName,
      xUnit: dataset.xUnit,
      yName: dataset.yName,
      yUnit: dataset.yUnit,
      zName: dataset.zName,
      zUnit: dataset.zUnit,
    };

    (window as any).__lastOptimal = null;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/power-range-demo.csv';
          case 'preview_file':
            return ['x,y,z', '1000,20,300'];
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
          case 'extract_optimal_curve': {
            (window as any).__lastOptimal = args.request;
            return {
              points: [
                { power: 10, x: 2000, y: 47.75, z: 295 },
                { power: 30, x: 3000, y: 95.5, z: 285 },
                { power: 50, x: 4500, y: 106.11, z: 280 },
                { power: 70, x: 5900, y: 113.3, z: 278 },
              ],
              skippedPowers: [90],
            };
          }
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

  await dialog.locator('#power-mode-range').click();
  await expect(dialog.locator('#power-values')).toHaveCount(0);
  await expect(dialog.getByText(/将生成\s*5\s*个功率/)).toBeVisible();
  await expect(dialog.getByText('20, 40, 60, 80, 100')).toBeVisible();

  await dialog.locator('#power-start').fill('0');
  await expect(dialog.getByText('起点必须为大于 0 的有限数值')).toBeVisible();
  await dialog.locator('#power-start').fill('20');
  await dialog.locator('#power-step').fill('20');
  await dialog.locator('#power-end').fill('80');
  await expect(dialog.getByText(/将生成\s*4\s*个功率/)).toBeVisible();
  await expect(dialog.getByText('20, 40, 60, 80')).toBeVisible();

  await dialog.getByRole('button', { name: '生成等功率线' }).click();
  await expect(
    dialog.getByText('已生成 3 条等功率线，1 个功率超出当前图幅已跳过'),
  ).toBeVisible();
  const powerTraceNames = () =>
    page.evaluate(() =>
      ((document.querySelector('.js-plotly-plot') as any)?.data ?? [])
        .map((trace: any) => trace.name)
        .filter((name: unknown) => typeof name === 'string' && name.startsWith('等功率 ')),
    );
  await expect.poll(powerTraceNames).toEqual(['等功率 20 kW', '等功率 40 kW', '等功率 60 kW']);

  await dialog.locator('#power-start').fill('10');
  await dialog.locator('#power-step').fill('20');
  await dialog.locator('#power-end').fill('90');
  await expect(dialog.getByText(/将生成\s*5\s*个功率/)).toBeVisible();
  await expect(dialog.getByText('10, 30, 50, 70, 90')).toBeVisible();
  await dialog.locator('#optimal-objective').selectOption('max');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastOptimal?.powers))
    .toEqual([10, 30, 50, 70, 90]);
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastOptimal?.objective))
    .toBe('max');
  await expect(
    dialog.getByText('已生成最优曲线：4 个最优点，跳过 1 个功率'),
  ).toBeVisible();
  await expect(dialog.getByText('最优曲线（z 最大）')).toBeVisible();

  await dialog.getByRole('button', { name: '完成' }).click();
  await expect(dialog).toHaveCount(0);
  const optimalTrace = await page.evaluate(() => {
    const data = ((document.querySelector('.js-plotly-plot') as any)?.data ?? []) as any[];
    const trace = data.find((item) => item.name === '最优曲线（z 最大）');
    return trace ? { x: trace.x, y: trace.y } : null;
  });
  expect(optimalTrace).toEqual({
    x: [2000, 3000, 4500, 5900],
    y: [47.75, 95.5, 106.11, 113.3],
  });
});
