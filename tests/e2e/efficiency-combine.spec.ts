import { expect, test } from '@playwright/test';

test('combines engine BSFC map and motor efficiency map with ratio and mechanical efficiency', async ({ page }) => {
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
      zName: base < 215 ? '发动机比油耗' : '电机效率',
      zUnit: base < 215 ? 'g/kWh' : '%',
      extent: { xmin: 1000, xmax: 5400, ymin: 20, ymax: 120, zmin: base, zmax: base + 12 },
    });

    const engine = makeDataset('ds_engine', '发动机万有特性.csv', 200);
    const motor = makeDataset('ds_motor', '电机效率map.csv', 215);
    const wot = { name: 'WOT', x: [1000, 5400], y: [45, 100], labels: [null, null] };

    const makeGrid = (base: number) => {
      const x = Array.from({ length: 8 }, (_, i) => 1000 + i * (4400 / 7));
      const y = Array.from({ length: 8 }, (_, j) => 20 + j * (100 / 7));
      const z: number[] = [];
      for (let row = 0; row < 8; row += 1) {
        for (let col = 0; col < 8; col += 1) {
          z.push(base + col * 1.5 + row * 1.0);
        }
      }
      return { x, y, z, nx: 8, ny: 8 };
    };

    const payloadFromGrid = (grid: any, reqHull: Array<[number, number]>) => {
      const finite = grid.z.filter((v: number | null) => typeof v === 'number' && Number.isFinite(v)) as number[];
      const zmin = Math.min(...finite);
      const zmax = Math.max(...finite);
      const count = 5;
      const levels = Array.from({ length: count }, (_, i) => zmin + ((i + 1) * (zmax - zmin)) / (count + 1));
      const colors = ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725'];
      return {
        grid,
        hull: reqHull,
        levels,
        bands: levels.concat([zmax + 1]).map((hi: number, i: number, all: number[]) => ({
          lo: i === 0 ? zmin : all[i - 1],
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
        labelFormat: '.1f',
        line: { color: '#2b2b2b', width: 1, smoothing: 0 },
        wotLine: wot.x.map((x, i) => [x, wot.y[i]]),
        wotLabels: [null, null],
        zmin,
        zmax,
        xName: '转速',
        xUnit: 'rpm',
        yName: '扭矩',
        yUnit: 'N·m',
        zName: '综合油耗',
        zUnit: 'g/kWh',
      };
    };

    (window as any).__lastCombine = null;
    (window as any).__buildCalls = 0;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'preview_file':
            return ['N,PME,BEFF,WOT', '1000,45,200,A', '2200,70,208,', '3800,95,212,', '5400,100,206,E'];
          case 'import_map':
            return String(args?.path ?? '').includes('电机') ? motor : engine;
          case 'interpolate_grid': {
            const base = Number(args?.points?.[0]?.z ?? 200);
            const grid = makeGrid(base);
            return { grid, displayGrid: grid, hull };
          }
          case 'build_map': {
            (window as any).__buildCalls += 1;
            const req = args.request;
            return payloadFromGrid(req.grid, req.hull?.length >= 4 ? req.hull : hull);
          }
          case 'build_wot':
            return wot;
          case 'list_colormaps':
            return {};
          case 'combine_efficiency_maps': {
            (window as any).__lastCombine = args;
            const base = args.request.base;
            const z = base.grid.z.map((value: number) => Number((value * 1.2).toFixed(2)));
            const grid = { ...base.grid, z };
            const displayGrid = { ...base.grid, z };
            return { grid, displayGrid, hull: base.hull?.length >= 4 ? base.hull : hull };
          }
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();

  const importFile = async (path: string) => {
    await page.getByRole('button', { name: '导入数据' }).click();
    await expect(page.getByRole('heading', { name: '导入三列散点' })).toBeVisible();
    await page.locator('#import-path').fill(path);
    await page.getByRole('button', { name: '预览', exact: true }).click();
    await expect(page.getByText('已读取 5 行')).toBeVisible();
    await page.getByRole('button', { name: '确认导入' }).click();
    await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
    await page.waitForTimeout(300);
  };

  await importFile('C:/data/发动机万有特性.csv');
  await importFile('C:/data/电机效率map.csv');

  await page.getByRole('button', { name: '数据运算' }).click();
  await expect(page.getByRole('heading', { name: '两幅 Map 图运算' })).toBeVisible();
  await page.getByRole('button', { name: /效率折算组合/ }).click();
  await expect(page.getByRole('heading', { name: '效率折算组合' })).toBeVisible();

  await page.getByLabel('M1 图').selectOption('ds_engine');
  await page.getByLabel('M2 图').selectOption('ds_motor');
  await page.locator('#eff-speed-ratio').fill('2.5');
  await page.locator('#eff-mech-efficiency').fill('1.2');
  await page.getByRole('button', { name: '生成折算图' }).click();
  await expect(page.getByText('机械传动效率必须在 (0, 1] 范围内，例如 0.92')).toBeVisible();
  expect(await page.evaluate(() => (window as any).__lastCombine)).toBeNull();

  await page.locator('#eff-mech-efficiency').fill('0.9');
  await page.locator('#eff-unit').selectOption('percent');
  await page.getByRole('button', { name: '生成折算图' }).click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const args = (window as any).__lastCombine?.request;
        if (!args) return null;
        return {
          ratio: args.speedRatio,
          mech: args.mechanicalEfficiency,
          unit: args.efficiencyUnit,
          baseZ: args.base.grid.z[0],
          auxZ: args.aux.grid.z[0],
        };
      }),
    )
    .toEqual({ ratio: 2.5, mech: 0.9, unit: 'percent', baseZ: 200, auxZ: 215 });

  await expect(page.getByRole('heading', { name: '效率折算组合' })).toHaveCount(0);
  const tab = page.getByRole('tab', { name: /切换到图件 效率折算/ });
  await expect(tab).toHaveAttribute('aria-selected', 'true');
  await expect(tab).toContainText('派生');
  await expect(tab).not.toContainText('差值');
  await expect
    .poll(() =>
      page.evaluate(() => {
        const gd = document.querySelector('.js-plotly-plot') as any;
        const contour = gd?.data?.find((trace: any) => trace.type === 'contour');
        return contour?.z?.flat()?.[0] ?? null;
      }),
    )
    .toBe(240);
  await expect(page).toHaveScreenshot('e2e-efficiency-combine.png', {
    maxDiffPixelRatio: 0.02,
  });

  const extremeBox = page.getByRole('checkbox', { name: '标记 Z 极值点（min / max）' });
  await expect(extremeBox).toBeEnabled();
  await extremeBox.check();
  const extrema = () =>
    page.evaluate(() => {
      const data = ((document.querySelector('.js-plotly-plot') as any)?.data ?? []) as any[];
      const min = data.find((trace) => trace.name === '极小值');
      const max = data.find((trace) => trace.name === '极大值');
      return min && max
        ? {
            min: { x: min.x?.[0], y: min.y?.[0] },
            max: { x: max.x?.[0], y: max.y?.[0] },
          }
        : null;
    });
  await expect.poll(extrema).toEqual({
    min: { x: 1000, y: 20 },
    max: { x: 5400, y: 120 },
  });

  await page.getByRole('button', { name: /曲线叠加/ }).click();
  const curveDialog = page.getByRole('dialog', { name: '自定义曲线叠加' });
  await expect(curveDialog).toBeVisible();
  await curveDialog.locator('#power-values').fill('20');
  await curveDialog.getByRole('button', { name: '生成等功率线' }).click();
  await expect(curveDialog.getByText('已生成 1 条等功率线')).toBeVisible();
  await curveDialog.getByRole('button', { name: '完成' }).click();
  await expect(curveDialog).toHaveCount(0);

  const hasPowerCurve = () =>
    page.evaluate(() =>
      ((document.querySelector('.js-plotly-plot') as any)?.data ?? []).some(
        (trace: any) => trace.name === '等功率 20 kW',
      ),
    );
  await expect.poll(hasPowerCurve).toBe(true);
  const buildCallsBeforeSwitch = await page.evaluate(() => (window as any).__buildCalls);

  const rawTab = page.getByRole('tab', { name: /切换到图件 发动机万有特性\.csv/ });
  await rawTab.click();
  await expect(rawTab).toHaveAttribute('aria-selected', 'true');
  await expect.poll(hasPowerCurve).toBe(false);
  await page.waitForTimeout(350);
  expect(await page.evaluate(() => (window as any).__buildCalls)).toBe(buildCallsBeforeSwitch);

  await tab.click();
  await expect(tab).toHaveAttribute('aria-selected', 'true');
  await expect.poll(hasPowerCurve).toBe(true);
  await page.waitForTimeout(350);
  expect(await page.evaluate(() => (window as any).__buildCalls)).toBe(buildCallsBeforeSwitch);
});
