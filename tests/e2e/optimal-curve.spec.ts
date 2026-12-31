import { expect, test } from '@playwright/test';

test('generates optimal curve from power list and overlays it on the map', async ({ page }) => {
  await page.addInitScript(() => {
    const xs = [1000, 2000, 3000, 4000, 5000, 6000];
    const ys = [20, 40, 60, 80, 100, 120];
    const grid = {
      x: xs,
      y: ys,
      z: ys.flatMap((y, row) => xs.map((_, col) => 300 - col * 2 - row * 2)),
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
      id: 'ds_optimal',
      sourceName: 'optimal-demo.csv',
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
            return 'C:/data/optimal-demo.csv';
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
                { power: 10, x: 2200, y: 43.4, z: 310 },
                { power: 20, x: 2600, y: 73.5, z: 300 },
                { power: 60, x: 5000, y: 114.6, z: 285 },
              ],
              skippedPowers: [200],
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
  await dialog.locator('#power-values').fill('10,20,60,200');
  await dialog.locator('#optimal-objective').selectOption('max');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();

  await expect
    .poll(() =>
      page.evaluate(() => {
        const req = (window as any).__lastOptimal;
        return req
          ? {
              powers: req.powers,
              objective: req.objective,
              samples: req.samplesPerPower,
              nx: req.grid?.nx,
            }
          : null;
      }),
    )
    .toEqual({ powers: [10, 20, 60, 200], objective: 'max', samples: 256, nx: 6 });
  await expect(
    dialog.getByText('已生成最优曲线：3 个最优点，跳过 1 个功率'),
  ).toBeVisible();
  await expect(dialog.getByText('最优曲线（z 最大）')).toBeVisible();
  await expect(dialog.getByText('3 点 · solid · 带标记')).toBeVisible();

  await dialog.getByRole('button', { name: '完成' }).click();
  await expect(dialog).toHaveCount(0);

  const trace = await page.evaluate(() => {
    const data = ((document.querySelector('.js-plotly-plot') as any)?.data ?? []) as any[];
    const found = data.find((item) => item.name === '最优曲线（z 最大）');
    return found
      ? {
          x: found.x,
          y: found.y,
          mode: found.mode,
          dash: found.line?.dash,
          width: found.line?.width,
          text: found.text,
        }
      : null;
  });
  expect(trace).toEqual({
    x: [2200, 2600, 5000],
    y: [43.4, 73.5, 114.6],
    mode: 'lines+markers',
    dash: 'solid',
    width: 2.2,
    text: [
      '最优曲线（z 最大） · 10 kW · z=310',
      '最优曲线（z 最大） · 20 kW · z=300',
      '最优曲线（z 最大） · 60 kW · z=285',
    ],
  });
});
