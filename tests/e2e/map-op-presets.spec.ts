import { expect, test } from '@playwright/test';

test('map operation presets persist and apply, last settings remembered, no page errors', async ({
  page,
}) => {
  const pageErrors: string[] = [];
  page.on('pageerror', (error) => pageErrors.push(error.message));

  await page.addInitScript(() => {
    const grid = {
      x: [1000, 2000, 3000, 4000, 5000],
      y: [20, 40, 60, 80, 100],
      z: [
        200, 210, 220, 230, 240, 205, 215, 225, 235, 245, 210, 220, 230, 240, 250, 215, 225,
        235, 245, 255, 220, 230, 240, 250, 260,
      ],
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
            const g = args.request.grid;
            const arr = Array.isArray(g.z) ? g.z : [];
            const flatZ = Array.isArray(arr[0]) ? arr.flat() : arr;
            return makePayload(flatZ);
          }
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          case 'combine_by_formula': {
            (window as any).__formulaRequests.push(args.request);
            const outGrid = {
              ...grid,
              z: grid.z.map((value) => Number((value * 1.5).toFixed(4))),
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
    await expect(page.getByRole('dialog').getByText(/已读取/)).toBeVisible();
    await page.getByRole('button', { name: '确认导入' }).click();
    await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
    await page.waitForTimeout(250);
  };

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();
  await importPath('C:/data/发动机万有特性.csv');
  await importPath('C:/data/电机效率.csv');

  await page.getByRole('button', { name: '数据运算' }).click();
  const dialog = page.getByRole('dialog');
  const openPresetDetails = async () => {
    const details = dialog.locator('details').filter({ hasText: '方案预置' });
    if (!(await details.evaluate((el) => (el as HTMLDetailsElement).open))) {
      await details.locator('summary').click();
    }
  };
  await dialog.getByRole('button', { name: '自定义公式', exact: true }).click();
  await dialog.locator('#formula-input').fill('M1 * 1.5 + max(M2, 20)');
  await dialog.locator('#m2-x-scale').fill('2');
  await dialog.locator('#m2-y-scale').fill('0.5');

  await openPresetDetails();
  await dialog.locator('#save-preset').click();
  await expect(dialog.getByRole('alert')).toContainText('请先输入方案名称');

  await dialog.locator('#preset-name-input').fill('自定义放大方案');
  await dialog.locator('#save-preset').click();
  await expect(dialog.getByText('已保存方案「自定义放大方案」')).toBeVisible();
  await expect(dialog.locator('#preset-select option')).toHaveCount(2);

  // 效率折算方案与公式方案分开存储与筛选
  await dialog.getByRole('button', { name: /效率折算组合/ }).click();
  await dialog.locator('#eff-speed-ratio').fill('2.5');
  await dialog.locator('#eff-mech-efficiency').fill('0.93');
  await dialog.locator('#eff-unit').selectOption('percent');
  await openPresetDetails();
  await expect(dialog.locator('#preset-select option')).toHaveCount(1);
  await dialog.locator('#preset-name-input').fill('折算方案A');
  await dialog.locator('#save-preset').click();
  await expect(dialog.getByText('已保存方案「折算方案A」')).toBeVisible();

  // 关闭再打开：参数不被重置；切回公式模式套用预置
  await dialog.getByRole('button', { name: '自定义公式', exact: true }).click();
  await dialog.locator('#formula-input').fill('M1 - M2');
  await dialog.getByRole('button', { name: '取消', exact: true }).click();
  await expect(dialog).toHaveCount(0);
  await page.getByRole('button', { name: '数据运算' }).click();
  await expect(page.getByRole('heading', { name: '自定义公式运算' })).toBeVisible();
  await expect(dialog.locator('#formula-input')).toHaveValue('M1 - M2');

  await openPresetDetails();
  await dialog.locator('#preset-select').selectOption({ label: '自定义放大方案' });
  await dialog.locator('#apply-preset').click();
  await expect(dialog.getByText('已套用方案「自定义放大方案」')).toBeVisible();
  await expect(dialog.locator('#formula-input')).toHaveValue('M1 * 1.5 + max(M2, 20)');
  await expect(dialog.locator('#m2-x-scale')).toHaveValue('2');
  await expect(dialog.locator('#m2-y-scale')).toHaveValue('0.5');

  // 用套用后的预置生成派生图
  await dialog.getByRole('button', { name: '生成公式结果' }).click();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => page.evaluate(() => (window as any).__formulaRequests.length)).toBe(1);
  const sent = await page.evaluate(() => {
    const r = (window as any).__formulaRequests[0];
    return { formula: r.formula, kx: r.m2XScale, ky: r.m2YScale };
  });
  expect(sent).toEqual({ formula: 'M1 * 1.5 + max(M2, 20)', kx: 2, ky: 0.5 });

  // 页面刷新后 localStorage 中的预置与上次参数仍然保留
  await page.reload();
  await expect(page.getByRole('button', { name: '导入数据' })).toBeVisible();
  await importPath('C:/data/发动机万有特性.csv');
  await importPath('C:/data/电机效率.csv');
  await page.getByRole('button', { name: '数据运算' }).click();
  await expect(page.getByRole('heading', { name: '自定义公式运算' })).toBeVisible();
  await expect(dialog.locator('#formula-input')).toHaveValue('M1 * 1.5 + max(M2, 20)');
  await openPresetDetails();
  await expect(dialog.locator('#preset-select option')).toHaveCount(2);

  await dialog.locator('#preset-select').selectOption({ label: '自定义放大方案' });
  await dialog.locator('#delete-preset').click();
  await expect(dialog.getByText('已删除方案「自定义放大方案」')).toBeVisible();
  await expect(dialog.locator('#preset-select option')).toHaveCount(1);

  await expect(dialog.getByRole('button', { name: '取消', exact: true })).toBeVisible();
  await dialog.getByRole('button', { name: '取消', exact: true }).click();

  // 切换极值点、等值线等状态不应触发 Svelte 循环更新报错
  await page.getByLabel('标记 Z 极值点（min / max）').check();
  await page.getByLabel('标记 Z 极值点（min / max）').uncheck();
  expect(pageErrors).toEqual([]);
});

test('MapOpDialog primary action buttons stay visible and clickable on short viewport', async ({ page }) => {
  await page.setViewportSize({ width: 1200, height: 600 });
  await page.addInitScript(() => {
    const grid = {
      x: [1000, 2000, 3000, 4000, 5000],
      y: [20, 40, 60, 80, 100],
      z: [
        200, 210, 220, 230, 240, 205, 215, 225, 235, 245, 210, 220, 230, 240, 250, 215, 225,
        235, 245, 255, 220, 230, 240, 250, 260,
      ],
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

    (window as any).__combineCalls = 0;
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
            const g = args.request.grid;
            const arr = Array.isArray(g.z) ? g.z : [];
            return makePayload(Array.isArray(arr[0]) ? arr.flat() : arr);
          }
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          case 'combine_efficiency_maps': {
            (window as any).__combineCalls += 1;
            return { grid, displayGrid: grid, hull };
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
    await expect(page.getByRole('dialog').getByText(/已读取/)).toBeVisible();
    await page.getByRole('button', { name: '确认导入' }).click();
    await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
    await page.waitForTimeout(250);
  };

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();
  await importPath('C:/data/发动机万有特性.csv');
  await importPath('C:/data/电机效率.csv');

  await page.getByRole('button', { name: '数据运算' }).click();
  const dialog = page.locator('.ui-dialog');
  await page.getByRole('button', { name: /效率折算组合/ }).click();
  const details = dialog.locator('details').filter({ hasText: '方案预置' });
  if (!(await details.evaluate((el) => (el as HTMLDetailsElement).open))) {
    await details.locator('summary').click();
  }

  const effButton = dialog.getByRole('button', { name: '生成折算图' });
  await expect(effButton).toBeVisible();
  const effBox = await effButton.boundingBox();
  expect(effBox).not.toBeNull();
  expect(effBox!.y).toBeGreaterThanOrEqual(0);
  expect(effBox!.y + effBox!.height).toBeLessThanOrEqual(600);
  await effButton.click();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => page.evaluate(() => (window as any).__combineCalls)).toBe(1);

  await page.getByRole('button', { name: '数据运算' }).click();
  await page.getByRole('button', { name: '自定义公式', exact: true }).click();
  const formulaButton = page.getByRole('button', { name: '生成公式结果' });
  await expect(formulaButton).toBeVisible();
  const formulaBox = await formulaButton.boundingBox();
  expect(formulaBox).not.toBeNull();
  expect(formulaBox!.y).toBeGreaterThanOrEqual(0);
  expect(formulaBox!.y + formulaBox!.height).toBeLessThanOrEqual(600);
});
