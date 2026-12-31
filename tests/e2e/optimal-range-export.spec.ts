import { expect, test } from '@playwright/test';

test('constrains optimal curve by speed/torque range and exports single or all curves to CSV', async ({
  page,
}) => {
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
      id: 'ds_optimal_range',
      sourceName: 'optimal-range.csv',
      points: [
        { x: 1200, y: 30, z: 298, wotMark: null, label: null },
        { x: 5500, y: 110, z: 284, wotMark: null, label: null },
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
    (window as any).__exports = [];
    (window as any).__nextSavePath = 'C:/exports/single';
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/optimal-range.csv';
          case 'plugin:dialog|save':
            return (window as any).__nextSavePath;
          case 'preview_file':
            return ['x,y,z', '1200,30,298'];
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
          case 'extract_optimal_curve':
            (window as any).__optimalRequests.push(args.request);
            return {
              points: [
                { power: 10, x: 2200, y: 43.4, z: 295 },
                { power: 20, x: 2600, y: 73.5, z: 290 },
              ],
              skippedPowers: [],
            };
          case 'write_export':
            (window as any).__exports.push({ path: args.path, dataUrl: args.dataUrl });
            return undefined;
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

  // 转速/扭矩区间约束：非法输入前端拦截，合法区间传给后端并体现在曲线命名
  await dialog.locator('#optimal-range-enabled').check();
  await dialog.locator('#optimal-x-min').fill('5000');
  await dialog.locator('#optimal-x-max').fill('4500');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  await expect(dialog.getByRole('alert')).toContainText('转速下限不能大于转速上限');
  await expect.poll(() => page.evaluate(() => (window as any).__optimalRequests.length)).toBe(0);

  await dialog.locator('#optimal-x-min').fill('2000');
  await dialog.locator('#optimal-y-min').fill('30');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();

  await expect
    .poll(() =>
      page.evaluate(() => {
        const req = (window as any).__optimalRequests.at(-1);
        return req
          ? {
              xMin: req.xMin,
              xMax: req.xMax,
              yMin: req.yMin,
              yMax: req.yMax,
              zMin: req.zMin,
              samples: req.samplesPerPower,
            }
          : null;
      }),
    )
    .toEqual({ xMin: 2000, xMax: 4500, yMin: 30, yMax: null, zMin: null, samples: 256 });

  const name1 = '最优曲线（z 最小 · n[2000, 4500] · T[30, 不限]）';
  await expect(dialog.getByText(name1, { exact: true })).toBeVisible();
  await expect(
    dialog.getByText('已生成最优曲线：2 个最优点（区间 n[2000, 4500] T[30, 不限]）'),
  ).toBeVisible();

  // 不同约束生成第二条最优曲线，名字可区分
  await dialog.locator('#optimal-x-min').fill('3000');
  await dialog.getByRole('button', { name: '生成最优曲线' }).click();
  const name2 = '最优曲线（z 最小 · n[3000, 4500] · T[30, 不限]）';
  await expect(dialog.getByText(name2, { exact: true })).toBeVisible();
  await expect(dialog.getByText('已添加曲线（2）')).toBeVisible();

  // 单条曲线 CSV：路径无扩展名自动补 .csv，格式与导入格式一致可直接回导
  await dialog
    .getByRole('button', { name: `导出曲线 ${name1} CSV` })
    .click();
  await expect(
    dialog.getByText(`已导出「${name1}」CSV：2 点 → C:/exports/single.csv`),
  ).toBeVisible();

  const decodeLast = () =>
    page.evaluate(() => {
      const last = (window as any).__exports.at(-1);
      const binary = atob(String(last.dataUrl).split(',')[1] ?? '');
      const bytes = Uint8Array.from(binary, (ch) => ch.charCodeAt(0));
      return { path: last.path, text: new TextDecoder().decode(bytes) };
    });

  const single = await decodeLast();
  expect(single.path).toBe('C:/exports/single.csv');
  const singlePlain = single.text.replace(/^\uFEFF/, '');
  expect(singlePlain).toBe(
    'x,y,label\n2200,43.4,10 kW · z=295\n2600,73.5,20 kW · z=290\n',
  );

  await dialog.locator('#curve-text').fill(singlePlain);
  await expect(dialog.getByText(/已解析\s*2\s*个点/)).toBeVisible();
  await dialog.locator('#curve-name').fill('回导曲线');
  await dialog.getByRole('button', { name: '添加到叠加列表' }).click();
  await expect(dialog.getByText('回导曲线')).toBeVisible();

  // 全部曲线导出为一个长表 CSV
  await page.evaluate(() => {
    (window as any).__nextSavePath = 'C:/exports/all-curves.csv';
  });
  await dialog.locator('#export-all-curves-csv').click();
  await expect(dialog.getByText('已导出 3 条曲线汇总 CSV → C:/exports/all-curves.csv')).toBeVisible();
  const all = await decodeLast();
  const allPlain = all.text.replace(/^\uFEFF/, '');
  const rows = allPlain.trim().split('\n');
  expect(rows[0]).toBe('curve_name,point,x,y,label');
  expect(rows).toHaveLength(1 + 6);
  expect(allPlain).toContain(`"${name1}",1,2200,43.4,`);
  expect(allPlain).toContain('回导曲线,2,2600,73.5,');
});
