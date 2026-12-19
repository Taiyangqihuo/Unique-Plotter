import { expect, test } from '@playwright/test';

test('motor preset matrix import and metadata unit conversion', async ({ page }) => {
  await page.addInitScript(() => {
    const X = [1000, 3000, 5000];
    const Y = [0, 100, 200];
    const Z = [80, 90, 85, 88, 94, 91, 82, 87, 83];
    const HULL: Array<[number, number]> = [
      [1000, 0],
      [5000, 0],
      [5000, 200],
      [1000, 200],
      [1000, 0],
    ];
    const previewLines = [
      'Y\\X,1000,3000,5000',
      '0,80,90,85',
      '100,88,94,91',
      '200,82,87,83',
    ];

    const datasetFromOptions = (opts: any) => {
      const points = [];
      for (let row = 0; row < Y.length; row += 1) {
        for (let col = 0; col < X.length; col += 1) {
          points.push({
            x: X[col],
            y: Y[row],
            z: Z[row * X.length + col],
            wotMark: null,
            label: `R${row + 1}C${col + 1}`,
          });
        }
      }
      return {
        id: 'ds_matrix',
        sourceName: 'motor_efficiency_matrix.csv',
        points,
        xName: opts.xName,
        xUnit: opts.xUnit,
        yName: opts.yName,
        yUnit: opts.yUnit,
        zName: opts.zName,
        zUnit: opts.zUnit,
        extent: { xmin: 1000, xmax: 5000, ymin: 0, ymax: 200, zmin: 80, zmax: 94 },
        matrix: { x: X, y: Y, z: Z, nx: 3, ny: 3 },
      };
    };

    const payloadFromGrid = (
      grid: any,
      hull: Array<[number, number]>,
      zName: string,
      zUnit: string,
      labelDecimals: number,
    ) => {
      const finite = grid.z.filter((v: number | null) => typeof v === 'number' && Number.isFinite(v));
      const zmin = Math.min(...finite);
      const zmax = Math.max(...finite);
      const levels = [zmin, zmin + (zmax - zmin) * 0.33, zmin + (zmax - zmin) * 0.66, zmax];
      const colors = ['#2455d6', '#38bdf8', '#fbbf24', '#f97316'];
      return {
        grid,
        hull,
        levels,
        bands: [zmin, ...levels, zmax + 1].slice(1).map((hi, i, all) => ({
          lo: i === 0 ? zmin : all[i - 1],
          hi,
          color: colors[i % colors.length],
        })),
        colorscale: [
          [0, colors[0]],
          [1, colors[colors.length - 1]],
        ],
        paletteNames: ['viridis', 'coolwarm'],
        fillEnabled: true,
        showColorLegend: true,
        reverse: false,
        labelShadow: false,
        labelFormat: `.${Number.isInteger(labelDecimals) ? labelDecimals : 1}f`,
        line: { color: '#2b2b2b', width: 1, smoothing: 0 },
        wotLine: [],
        wotLabels: [],
        zmin,
        zmax,
        xName: '转速',
        xUnit: 'rpm',
        yName: '扭矩',
        yUnit: 'N·m',
        zName,
        zUnit,
      };
    };

    (window as any).__calls = [];
    (window as any).__matrixOptions = null;
    (window as any).__lastMatrix = null;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        (window as any).__calls.push(cmd);
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'C:/data/motor_efficiency_matrix.csv';
          case 'preview_file':
            return previewLines;
          case 'import_matrix':
            (window as any).__matrixOptions = args.options;
            return datasetFromOptions(args.options);
          case 'import_map':
            throw new Error('matrix import must not call import_map');
          case 'matrix_grid': {
            (window as any).__lastMatrix = args.matrix;
            const grid = {
              x: args.matrix.x,
              y: args.matrix.y,
              z: args.matrix.z,
              nx: args.matrix.nx,
              ny: args.matrix.ny,
            };
            return { grid, displayGrid: grid, hull: HULL };
          }
          case 'interpolate_grid':
            throw new Error('matrix import must not call interpolate_grid');
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'build_map': {
            const req = args.request;
            return payloadFromGrid(req.grid, req.hull, req.zName, req.zUnit, req.labelDecimals);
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
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();

  await page.getByRole('button', { name: '导入数据' }).click();
  await expect(page.getByRole('heading', { name: '导入三列散点' })).toBeVisible();
  await expect(page.getByRole('button', { name: '预设 发动机万有特性' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await expect(page.getByLabel('X 轴名称')).toHaveValue('转速');
  await expect(page.getByLabel('X 轴单位')).toHaveValue('rpm');
  await expect(page.getByLabel('Z 轴名称')).toHaveValue('比油耗');
  await expect(page.getByLabel('Z 轴单位')).toHaveValue('g/kWh');

  await page.getByRole('button', { name: '预设 热焓图（压焓 h–p）' }).click();
  await expect(page.getByLabel('X 轴名称')).toHaveValue('比焓');
  await expect(page.getByLabel('X 轴单位')).toHaveValue('kJ/kg');
  await expect(page.getByLabel('Y 轴名称')).toHaveValue('压力');
  await expect(page.getByLabel('Y 轴单位')).toHaveValue('kPa');
  await expect(page.getByLabel('Z 轴名称')).toHaveValue('温度');
  await expect(page.getByLabel('Z 轴单位')).toHaveValue('°C');

  await page.getByRole('button', { name: '矩阵表格' }).click();
  await expect(page.getByRole('heading', { name: '导入矩阵表格成图' })).toBeVisible();
  await page.getByRole('button', { name: '预设 电机效率 MAP' }).click();
  await expect(page.getByLabel('X 轴名称')).toHaveValue('转速');
  await expect(page.getByLabel('X 轴单位')).toHaveValue('rpm');
  await expect(page.getByLabel('Y 轴名称')).toHaveValue('扭矩');
  await expect(page.getByLabel('Y 轴单位')).toHaveValue('N·m');
  await expect(page.getByLabel('Z 轴名称')).toHaveValue('效率');
  await expect(page.getByLabel('Z 轴单位')).toHaveValue('%');
  await expect(page.getByText(/首行为 X 坐标/)).toBeVisible();

  await page.locator('#import-path').fill('C:/data/motor_efficiency_matrix.csv');
  await page.getByRole('button', { name: '预览', exact: true }).click();
  await expect(page.getByText('已读取 4 行')).toBeVisible();
  await page.getByRole('button', { name: '确认导入' }).click();

  await expect
    .poll(() =>
      page.evaluate(() => {
        const heading = document.querySelector('h2.truncate');
        return heading?.textContent?.trim() ?? '';
      }),
    )
    .toBe('效率 · %');
  const importState = await page.evaluate(() => ({
    calls: (window as any).__calls as string[],
    options: (window as any).__matrixOptions,
  }));
  expect(importState.calls).toContain('import_matrix');
  expect(importState.calls).not.toContain('import_map');
  expect(importState.calls).not.toContain('interpolate_grid');
  expect(importState.options).toEqual({
    separator: 'auto',
    decimal: 'auto',
    xName: '转速',
    xUnit: 'rpm',
    yName: '扭矩',
    yUnit: 'N·m',
    zName: '效率',
    zUnit: '%',
  });

  await page.getByRole('button', { name: '插值', exact: true }).click();
  await expect(page.getByRole('heading', { name: '矩阵数据无需插值' })).toBeVisible();

  await page.getByRole('button', { name: '量纲单位' }).click();
  await expect(page.getByRole('heading', { name: '编辑坐标量纲与单位' })).toBeVisible();
  await expect(page.getByRole('button', { name: '预设 电机效率 MAP' })).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await page.getByLabel('Z 轴单位').fill('1');
  await expect(page.getByText('% → 1 · × 0.01')).toBeVisible();
  await expect(page.getByText('示例 80 → 0.8')).toBeVisible();
  await page.getByRole('button', { name: '应用量纲与单位' }).click();
  await expect(page.getByRole('heading', { name: '编辑坐标量纲与单位' })).toHaveCount(0);

  await expect
    .poll(() =>
      page.evaluate(() => {
        const heading = document.querySelector('h2.truncate');
        return heading?.textContent?.trim() ?? '';
      }),
    )
    .toBe('效率 · 1');
  await expect
    .poll(() =>
      page.evaluate(() => (window as any).__lastMatrix?.z?.[0] ?? null),
    )
    .toBe(0.8);
  const finalState = await page.evaluate(() => ({
    matrixGridCalls: ((window as any).__calls as string[]).filter((cmd) => cmd === 'matrix_grid').length,
    interpolateCalls: ((window as any).__calls as string[]).filter((cmd) => cmd === 'interpolate_grid').length,
  }));
  expect(finalState.matrixGridCalls).toBeGreaterThanOrEqual(2);
  expect(finalState.interpolateCalls).toBe(0);

  await expect(page).toHaveScreenshot('e2e-matrix-motor.png', {
    maxDiffPixelRatio: 0.02,
  });
});
