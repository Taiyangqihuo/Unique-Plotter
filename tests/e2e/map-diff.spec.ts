import { expect, test } from '@playwright/test';

test('import preview is tabular and two maps compute a difference', async ({ page }) => {
  await page.addInitScript(() => {
    const hull: Array<[number, number]> = [
      [1000, 20],
      [5400, 20],
      [5400, 120],
      [1000, 120],
      [1000, 20],
    ];

    const makeDataset = (id: string, name: string, base: number) => ({
      id,
      sourceName: name,
      points: [
        { x: 1000, y: 45, z: base, wotMark: 'start', label: null },
        { x: 2200, y: 70, z: base + 8, wotMark: null, label: null },
        { x: 3800, y: 95, z: base + 12, wotMark: null, label: null },
        { x: 5400, y: 100, z: base + 6, wotMark: 'end', label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 5400, ymin: 20, ymax: 120, zmin: base, zmax: base + 12 },
    });

    const datasetA = makeDataset('ds_a', '基准图A.csv', 200);
    const datasetB = makeDataset('ds_b', '对比图B.csv', 215);
    const wot = { name: 'WOT', x: [1000, 2200, 3800, 5400], y: [45, 70, 95, 100], labels: [null, null, null, null] };

    const makeGrid = (base: number) => {
      const x = Array.from({ length: 30 }, (_, i) => 1000 + i * (4400 / 29));
      const y = Array.from({ length: 30 }, (_, j) => 20 + j * (100 / 29));
      const isContrast = base >= 215;
      const z: number[] = [];
      for (let row = 0; row < 30; row += 1) {
        for (let col = 0; col < 30; col += 1) {
          z.push(base + col * (isContrast ? 0.56 : 0.4) + row * (isContrast ? 0.32 : 0.2));
        }
      }
      return { x, y, z, nx: 30, ny: 30 };
    };

    const payloadFromGrid = (grid: any, reqHull: Array<[number, number]>) => {
      const finite = grid.z.filter((v: number | null) => typeof v === 'number' && Number.isFinite(v));
      const zmin = Math.min(...finite);
      const zmax = Math.max(...finite);
      const count = 6;
      const levels = Array.from({ length: count }, (_, i) => zmin + ((i + 1) * (zmax - zmin)) / (count + 1));
      const colors = ['#3b4cc0', '#6788ee', '#9abbff', '#f2cbb7', '#ee8468', '#b40426'];
      const palette = zmin < 0 ? colors : ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725', '#f8953f'];
      return {
        grid,
        hull: reqHull,
        levels,
        bands: levels.concat([zmax + 1]).map((hi: number, i: number, all: number[]) => ({
          lo: i === 0 ? zmin : all[i - 1],
          hi,
          color: palette[i % palette.length],
        })),
        colorscale: [
          [0, palette[0]],
          [1, palette[palette.length - 1]],
        ],
        paletteNames: ['viridis', 'coolwarm'],
        fillEnabled: true,
        showColorLegend: true,
        reverse: false,
        labelShadow: false,
        labelFormat: '.1f',
        line: { color: '#2b2b2b', width: 1, smoothing: 0 },
        wotLine: wot.x.map((x, i) => [x, wot.y[i]]),
        wotLabels: [null, null, null, null],
        zmin,
        zmax,
        xName: '转速',
        xUnit: 'rpm',
        yName: '扭矩',
        yUnit: 'N·m',
        zName: '比油耗',
        zUnit: 'g/kWh',
      };
    };

    (window as any).__calls = [];
    (window as any).__lastOp = null;
    (window as any).__tokens = 0;
    const previewLines = [
      '# 测试数据头',
      'N,PME,BEFF,WOT',
      '1000,45,330,A',
      '2200,70,318,',
      '3800,95,306,',
    ];

    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        (window as any).__calls.push(cmd);
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/基准图A.csv';
          case 'preview_file':
            return previewLines;
          case 'import_map':
            return String(args?.path ?? '').includes('B') ? datasetB : datasetA;
          case 'interpolate_grid': {
            const base = Number(args?.points?.[0]?.z ?? 200);
            const grid = makeGrid(base);
            return { grid, displayGrid: grid, hull };
          }
          case 'build_map': {
            const req = args.request;
            return payloadFromGrid(req.grid, req.hull ?? []);
          }
          case 'build_wot':
            return wot;
          case 'list_colormaps':
            return {};
          case 'map_operation': {
            (window as any).__lastOp = args;
            const g1 = args.m1.grid;
            const g2 = args.m2.grid;
            const z = g1.z.map((v: number, i: number) => v - g2.z[i]);
            const grid = { ...g1, z };
            const displayGrid = { ...g1, z };
            return { grid, displayGrid, hull: args.m1.hull?.length >= 4 ? args.m1.hull : hull };
          }
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();

  const importFile = async (path: string, inspectPreview = false, checkEmpty = false) => {
    await page.getByRole('button', { name: '导入数据' }).click();
    await expect(page.getByRole('heading', { name: '导入三列散点' })).toBeVisible();
    if (checkEmpty) {
      await page.getByRole('button', { name: '预览', exact: true }).click();
      await expect(page.getByRole('alert')).toHaveText(
        '请先选择数据文件或输入文件路径，再点击预览',
      );
      await expect(page.getByText('暂无预览')).toBeVisible();
    }
    await page.locator('#import-path').fill(path);
    await expect(page.getByRole('alert')).toHaveCount(0);
    await page.getByRole('button', { name: '预览', exact: true }).click();
    await expect(page.getByText('已读取 5 行')).toBeVisible();
    await expect(page.locator('table thead th')).toHaveCount(5);
    const roles = await page.evaluate(() =>
      [...document.querySelectorAll('table thead th')].map((th) => th.textContent?.replace(/\s+/g, '').trim()),
    );
    expect(roles).toEqual(['行', 'AX', 'BY', 'CZ', 'DWOT']);
    await expect(page.getByText('表头', { exact: true }).first()).toBeVisible();
    await expect(page.getByText('#1', { exact: true })).toBeVisible();
    await expect(page.getByText('表头 2 行')).toBeVisible();
    if (inspectPreview) {
      await expect(page).toHaveScreenshot('e2e-import-preview.png', {
        maxDiffPixelRatio: 0.02,
      });
    }
    await page.getByRole('button', { name: '确认导入' }).click();
    await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
    await page.waitForTimeout(400);
  };

  await importFile('C:/data/基准图A.csv', false, true);
  await importFile('C:/data/对比图B.csv', true);

  const operationButton = page.getByRole('button', { name: '数据运算' });
  await expect(operationButton).toBeEnabled();
  await operationButton.click();
  await expect(page.getByRole('heading', { name: '两幅 Map 图运算' })).toBeVisible();

  await expect(page.getByLabel('M1 图')).toHaveValue('ds_b');
  await expect(page.getByLabel('M2 图')).toHaveValue('ds_a');
  await expect(page.getByLabel('运算', { exact: true })).toHaveValue('diff');

  await page.getByLabel('M2 图').selectOption('ds_b');
  await expect(page.getByText('M1 与 M2 当前是同一幅图，差值为 0；请选择两幅不同数据集。')).toBeVisible();
  await expect(page.getByRole('button', { name: '应用运算' })).toBeDisabled();
  await page.getByLabel('M2 图').selectOption('ds_a');
  await expect(page.getByRole('button', { name: '应用运算' })).toBeEnabled();
  await page.getByRole('button', { name: '应用运算' }).click();

  await expect(page.getByRole('heading', { name: '两幅 Map 图运算' })).toHaveCount(0);
  await expect(page.getByRole('heading', { name: /差值 M1 − M2/ })).toBeVisible();
  const op = await page.evaluate(() => (window as any).__lastOp);
  expect(op.op).toBe('diff');
  expect(op.opType).toBe('byMatrix');
  expect(op.m1.grid.z[0]).toBe(215);
  expect(op.m2.grid.z[0]).toBe(200);
  expect(op.m1.hull.length).toBe(5);
  expect(op.m2.displayGrid.z.length).toBe(900);
  await expect
    .poll(() =>
      page.evaluate(() => {
        const gd = document.querySelector('.js-plotly-plot') as any;
        const contour = gd?.data?.find((t: any) => t.type === 'contour');
        return contour?.z?.flat()?.[0] ?? null;
      }),
    )
    .toBe(15);
  const diffZero = await page.evaluate(() => {
    const gd = document.querySelector('.js-plotly-plot') as any;
    const contour = gd.data.find((t: any) => t.type === 'contour');
    const flat = contour.z.flat();
    const covers = gd.data.filter((t: any) => t.type === 'scatter' && t.fill === 'toself').length;
    return { first: flat[0], covers };
  });
  expect(diffZero.first).toBe(15);
  expect(diffZero.covers).toBe(4);
  await expect(page).toHaveScreenshot('e2e-map-diff.png', {
    maxDiffPixelRatio: 0.02,
  });

  const tabs = page.getByRole('tab');
  await expect(tabs).toHaveCount(3);
  const rawA = page.getByRole('tab', { name: '切换到图件 基准图A.csv', exact: true });
  const rawB = page.getByRole('tab', { name: '切换到图件 对比图B.csv', exact: true });
  const diffTab = page.getByRole('tab', { name: '切换到图件 对比图B − 基准图A', exact: true });
  await expect(rawA).toBeVisible();
  await expect(rawB).toBeVisible();
  await expect(diffTab).toHaveAttribute('aria-selected', 'true');

  await rawA.click();
  await expect(rawA).toHaveAttribute('aria-selected', 'true');
  await expect(diffTab).toHaveAttribute('aria-selected', 'false');
  await expect(page.getByRole('heading', { name: '比油耗 · g/kWh', exact: true })).toBeVisible();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const gd = document.querySelector('.js-plotly-plot') as any;
        const contour = gd?.data?.find((t: any) => t.type === 'contour');
        return contour?.z?.flat()?.[0] ?? null;
      }),
    )
    .toBe(200);
  const callsAfterSwitch = await page.evaluate(() => {
    const calls = (window as any).__calls as string[];
    return {
      interpolate: calls.filter((cmd) => cmd === 'interpolate_grid').length,
      buildMap: calls.filter((cmd) => cmd === 'build_map').length,
      operation: calls.filter((cmd) => cmd === 'map_operation').length,
    };
  });
  expect(callsAfterSwitch.interpolate).toBe(2);
  expect(callsAfterSwitch.operation).toBe(1);

  await diffTab.click();
  await expect(diffTab).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('heading', { name: /差值 M1 − M2/ })).toBeVisible();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const gd = document.querySelector('.js-plotly-plot') as any;
        const contour = gd?.data?.find((t: any) => t.type === 'contour');
        return contour?.z?.flat()?.[0] ?? null;
      }),
    )
    .toBe(15);
  const callsAfterReturn = await page.evaluate(
    () =>
      ((window as any).__calls as string[]).filter((cmd) => cmd === 'interpolate_grid')
        .length,
  );
  expect(callsAfterReturn).toBe(2);

  await page.getByRole('button', { name: '数据运算' }).click();
  await expect(page.getByRole('heading', { name: '两幅 Map 图运算' })).toBeVisible();
  await expect(page.getByLabel('M1 图')).toHaveValue('derived:1');
  await expect(page.getByLabel('M2 图')).toHaveValue('ds_a');
  const derivedOptionText = await page
    .getByLabel('M1 图')
    .locator('option:checked')
    .textContent();
  expect(derivedOptionText).toContain('对比图B − 基准图A');
  expect(derivedOptionText).toContain('派生图');
  await page.getByRole('button', { name: '关闭', exact: true }).click();
  await expect(page.getByRole('heading', { name: '两幅 Map 图运算' })).toHaveCount(0);

  await page.getByRole('button', { name: '关闭图件 对比图B.csv' }).click();
  await expect(page.getByRole('tab')).toHaveCount(1);
  await expect(page.getByRole('tab')).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('.js-plotly-plot:visible').first()).toBeVisible();
  await expect(page.getByRole('heading', { name: /差值 M1 − M2/ })).toHaveCount(0);

  await page.getByRole('button', { name: /^关闭图件 / }).click();
  await expect(page.getByRole('tab')).toHaveCount(0);
  await expect(page.getByText('尚未导入图件')).toBeVisible();
  await expect(page.locator('.js-plotly-plot:visible')).toHaveCount(0);
});
