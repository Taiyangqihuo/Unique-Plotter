import { expect, test } from '@playwright/test';

test('filters optimal curve by Z range and exports CSV', async ({ page }) => {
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
      id: 'ds_optimal_constraint',
      sourceName: 'optimal-constraint-demo.csv',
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

    (window as any).__optimalRequests = [];
    (window as any).__lastExport = null;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/optimal-constraint-demo.csv';
          case 'plugin:dialog|save':
            return 'C:/exports/optimal.csv';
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
            (window as any).__optimalRequests.push(args.request);
            return {
              points: [
                { power: 10, x: 2200, y: 43.4, z: 300 },
                { power: 60, x: 5000, y: 114.6, z: 295 },
              ],
              skippedPowers: [20, 80],
            };
          }
          case 'write_export': {
            (window as any).__lastExport = { path: args.path, dataUrl: args.dataUrl };
            return undefined;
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

  await dialog.locator('#optimal-filter-enabled').check();
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  await expect(dialog.getByRole('alert')).toContainText(
    '请至少填写 Z 下限或上限之一，或关闭 Z 值过滤',
  );
  await expect
    .poll(() => page.evaluate(() => (window as any).__optimalRequests.length))
    .toBe(0);

  await dialog.locator('#optimal-z-min').fill('400');
  await dialog.locator('#optimal-z-max').fill('300');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  await expect(dialog.getByRole('alert')).toContainText('Z 下限不能大于 Z 上限');
  await expect
    .poll(() => page.evaluate(() => (window as any).__optimalRequests.length))
    .toBe(0);

  await dialog.locator('#optimal-z-min').fill('290');
  await dialog.locator('#optimal-z-max').fill('310');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const list = (window as any).__optimalRequests as any[];
        const req = list.at(-1);
        return req
          ? {
              powers: req.powers,
              objective: req.objective,
              zMin: req.zMin,
              zMax: req.zMax,
              samples: req.samplesPerPower,
            }
          : null;
      }),
    )
    .toEqual({
      powers: [20, 40, 60, 80],
      objective: 'min',
      zMin: 290,
      zMax: 310,
      samples: 256,
    });
  await expect(
    dialog.getByText('已生成最优曲线：2 个最优点，跳过 2 个功率（Z 值过滤 [290, 310]）'),
  ).toBeVisible();
  const filteredName = '最优曲线（z 最小 · Z[290, 310]）';
  await expect(dialog.getByText(filteredName, { exact: true })).toBeVisible();
  await expect(dialog.getByText('2 点 · solid · 带标记')).toBeVisible();

  await dialog
    .getByRole('button', { name: `导出曲线 ${filteredName} CSV` })
    .click();
  await expect(
    dialog.getByText(`已导出「${filteredName}」CSV：2 点 → C:/exports/optimal.csv`),
  ).toBeVisible();

  const exported = await page.evaluate(() => {
    const last = (window as any).__lastExport;
    if (!last) return null;
    const encoded = String(last.dataUrl).split(',')[1] ?? '';
    const binary = atob(encoded);
    const bytes = Uint8Array.from(binary, (char) => char.charCodeAt(0));
    return {
      path: last.path,
      hasBom: bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf,
      text: new TextDecoder().decode(bytes),
    };
  });
  expect(exported).toEqual({
    path: 'C:/exports/optimal.csv',
    hasBom: true,
    text: 'x,y,label\n2200,43.4,10 kW · z=300\n5000,114.6,60 kW · z=295\n',
  });

  await dialog.locator('#optimal-filter-enabled').uncheck();
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const req = (window as any).__optimalRequests.at(-1);
        return req ? { zMin: req.zMin, zMax: req.zMax } : null;
      }),
    )
    .toEqual({ zMin: null, zMax: null });
  await expect(
    dialog.getByText('已生成最优曲线：2 个最优点，跳过 2 个功率'),
  ).toBeVisible();
});
