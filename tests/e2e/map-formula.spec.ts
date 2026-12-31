import { expect, test } from '@playwright/test';

test('custom formula map combine supports presets, coordinate scales and readable errors', async ({ page }) => {
  await page.addInitScript(() => {
    const grid = {
      x: [1000, 2000, 3000, 4000, 5000],
      y: [20, 40, 60, 80, 100],
      z: [200, 210, 220, 230, 240, 205, 215, 225, 235, 245, 210, 220, 230, 240, 250, 215, 225, 235, 245, 255, 220, 230, 240, 250, 260],
      nx: 5,
      ny: 5,
    };
    const hull: Array<[number, number]> = [
      [1000, 20],
      [5000, 20],
      [5000, 100],
      [1000, 100],
      [1000, 20],
    ];
    const makeDataset = (id: string, sourceName: string, zBase: number) => ({
      id,
      sourceName,
      points: [
        { x: 1000, y: 20, z: zBase, wotMark: null, label: null },
        { x: 5000, y: 100, z: zBase + 60, wotMark: null, label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 5000, ymin: 20, ymax: 100, zmin: zBase, zmax: zBase + 60 },
    });
    const engine = makeDataset('ds_engine', '发动机万有特性.csv', 200);
    const motor = makeDataset('ds_motor', '电机效率map.csv', 90);

    const makePayload = (zValues: number[]) => ({
      grid: { ...grid, z: zValues },
      hull,
      levels: [210, 220, 230, 240],
      bands: [
        { lo: 200, hi: 210, color: '#440154' },
        { lo: 210, hi: 220, color: '#31688e' },
        { lo: 220, hi: 230, color: '#35b779' },
        { lo: 230, hi: 240, color: '#fde725' },
      ],
      colorscale: [
        [0, '#440154'],
        [1, '#fde725'],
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
      zmin: 200,
      zmax: 240,
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
    });

    (window as any).__formulaRequests = [];
    (window as any).__formulaResults = [];
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'preview_file':
            return ['x,y,z', '1000,20,200'];
          case 'import_map':
            return String(args?.path ?? '').includes('电机') ? motor : engine;
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map': {
            const gridArg = args.request.grid;
            const arr = Array.isArray(gridArg.z) ? gridArg.z : [];
            const flatZ = Array.isArray(arr[0]) ? arr.flat() : arr;
            (window as any).__formulaResults.push(flatZ[0]);
            return makePayload(flatZ);
          }
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          case 'combine_by_formula': {
            const req = args.request;
            (window as any).__formulaRequests.push(req);
            if (String(req.formula).includes('M3')) {
              throw { message: '未知标识符 M3，请使用 M1 或 M2' };
            }
            const outGrid = {
              ...grid,
              z: grid.z.map((value) => Number((value * 1.25).toFixed(4))),
            };
            return { grid: outGrid, displayGrid: outGrid, hull };
          }
          default:
            return undefined;
        }
      },
    };
  });

  const importPath = async (path: string) => {
    await page.getByRole('button', { name: '导入数据' }).click();
    await page.locator('#import-path').fill(path);
    await page.getByRole('button', { name: '预览', exact: true }).click();
    await expect(page.getByText('已读取')).toBeVisible();
    await page.getByRole('button', { name: '确认导入' }).click();
    await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
    await page.waitForTimeout(300);
  };

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();
  await importPath('C:/data/发动机万有特性.csv');
  await importPath('C:/data/电机效率.csv');

  await page.getByRole('button', { name: '数据运算' }).click();
  const dialog = page.getByRole('dialog', { name: '自定义公式运算' });
  await page.getByRole('button', { name: '自定义公式', exact: true }).click();
  await expect(dialog).toBeVisible();
  await expect(dialog.locator('#formula-input')).toHaveValue('M1 - M2');

  await dialog.getByRole('button', { name: '效率折算（M2 百分数 0–100）' }).click();
  await expect(dialog.locator('#formula-input')).toHaveValue('M1 / (0.92 * (M2 / 100))');
  await expect(dialog.locator('#m2-y-scale')).toHaveValue('0.92');

  await dialog.locator('#m2-y-scale').fill('0.46');
  await dialog.locator('#m2-x-scale').fill('2');
  await dialog.locator('#formula-input').fill('M3 + 1');
  await dialog.getByRole('button', { name: '生成公式结果' }).click();
  await expect(dialog.getByRole('alert')).toContainText('未知标识符 M3');
  await expect(dialog.getByRole('alert')).not.toContainText('[object Object]');

  await dialog.locator('#formula-input').fill('M1 / (0.92 * (M2 / 100))');
  await dialog.getByLabel('M1 图').selectOption('ds_engine');
  await dialog.getByLabel('M2 图').selectOption('ds_motor');
  await dialog.getByRole('button', { name: '生成公式结果' }).click();

  await expect(dialog).toHaveCount(0);
  await expect
    .poll(() => page.evaluate(() => (window as any).__formulaRequests.length))
    .toBe(2);
  const req = await page.evaluate(() => (window as any).__formulaRequests[1]);
  expect({
    formula: req.formula,
    m2XScale: req.m2XScale,
    m2YScale: req.m2YScale,
    opType: req.opType,
    hasGridOperands: Boolean(req.m1?.grid?.nx && req.m2?.grid?.nx),
  }).toEqual({
    formula: 'M1 / (0.92 * (M2 / 100))',
    m2XScale: 2,
    m2YScale: 0.46,
    opType: 'byM1Coords',
    hasGridOperands: true,
  });
  const activeTab = page.getByRole('tab', { selected: true });
  await expect(activeTab).toContainText('公式');
  await expect(activeTab).toContainText('派生');
});
