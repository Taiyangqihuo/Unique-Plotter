import { expect, test } from '@playwright/test';

test('relaxes contour, grid, power, point and display-sampling limits without losing performance', async ({
  page,
}) => {
  await page.addInitScript(() => {
    const nx = 240;
    const ny = 6;
    const xs = Array.from({ length: nx }, (_, i) => 1000 + (i * 4000) / (nx - 1));
    const ys = [20, 36, 52, 68, 84, 100];
    const z = ys.flatMap((y, row) => xs.map((x) => 280 + ((x - 1000) / 4000) * 35 + row * 2));
    const fullGrid = { x: xs, y: ys, z, nx, ny };
    const hull: Array<[number, number]> = [
      [1000, 20],
      [5000, 20],
      [5000, 100],
      [1000, 100],
      [1000, 20],
    ];
    const dataset = {
      id: 'ds_limits',
      sourceName: 'limits-map.csv',
      points: [
        { x: 1200, y: 30, z: 290, wotMark: null, label: null },
        { x: 4800, y: 90, z: 320, wotMark: null, label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 5000, ymin: 20, ymax: 100, zmin: 280, zmax: 330 },
    };
    const bandColors = ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725'];
    const payload = {
      grid: fullGrid,
      hull,
      levels: [280, 290, 300],
      bands: [290, 300, 310, 320, 330].map((hi, i) => ({
        lo: 280 + i * 10,
        hi,
        color: bandColors[i],
      })),
      colorscale: [
        [0, '#440154'],
        [1, '#fde725'],
      ],
      paletteNames: ['viridis'],
      fillEnabled: true,
      showColorLegend: true,
      reverse: false,
      labelShadow: false,
      labelFormat: '.0f',
      line: { color: '#2b2b2b', width: 1, smoothing: 0 },
      wotLine: [],
      wotLabels: [],
      zmin: 280,
      zmax: 330,
      xName: dataset.xName,
      xUnit: dataset.xUnit,
      yName: dataset.yName,
      yUnit: dataset.yUnit,
      zName: dataset.zName,
      zUnit: dataset.zUnit,
    };

    const curveLog =
      'x,y,label\n' +
      Array.from({ length: 6000 }, (_, i) => {
        const x = 1100 + ((i * 37) % 3800);
        const y = 25 + (i % 70);
        return `${x},${y},p${i}`;
      }).join('\n') +
      '\n';
    const overlayLog =
      Array.from({ length: 6500 }, (_, i) => {
        const x = 1500 + (i % 3000);
        const y = 30 + (i % 50);
        return `${x},${y},${(i % 10) + 1},pt${i}`;
      }).join('\n') +
      '\n';

    (window as any).__openCount = 0;
    (window as any).__interpCalls = [];
    (window as any).__optimalRequests = [];
    (window as any).__textReads = [];
    (window as any).__lastBuildExpr = '';
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open': {
            (window as any).__openCount += 1;
            const n = (window as any).__openCount;
            if (n === 1) return 'C:/data/limits-map.csv';
            if (n === 2) return 'C:/logs/curve-log.csv';
            return 'C:/logs/overlay-log.csv';
          }
          case 'read_text_file': {
            (window as any).__textReads.push(args.path);
            const p = String(args?.path ?? '');
            if (p.includes('curve-log')) return curveLog;
            if (p.includes('overlay-log')) return overlayLog;
            return '';
          }
          case 'preview_file':
            return ['x,y,z', '1200,30,290'];
          case 'import_map':
            return dataset;
          case 'interpolate_grid':
            (window as any).__interpCalls.push(args.options);
            return { grid: fullGrid, displayGrid: fullGrid, hull };
          case 'build_map':
            (window as any).__lastBuildExpr = args.request.levelExpression;
            return payload;
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          case 'extract_optimal_curve':
            (window as any).__optimalRequests.push(args.request);
            return {
              points: [
                { power: 1, x: 2000, y: 47.75, z: 300 },
                { power: 100, x: 4000, y: 238.75, z: 290 },
                { power: 200, x: 5000, y: 382, z: 285 },
              ],
              skippedPowers: [],
            };
          default:
            return undefined;
        }
      },
    };
  });

  const contourXLength = () =>
    page.evaluate(() => {
      const plots = Array.from(document.querySelectorAll('.js-plotly-plot')).filter(
        (el) => (el as HTMLElement).offsetParent !== null,
      ) as any[];
      const data = (plots[0]?.data ?? []) as any[];
      const trace = data.find(
        (item) => item.type === 'contour' && item.contours?.type === 'levels',
      );
      return trace && Array.isArray(trace.x) ? trace.x.length : null;
    });

  const traceInfo = (name: string) =>
    page.evaluate((traceName) => {
      const plots = Array.from(document.querySelectorAll('.js-plotly-plot')).filter(
        (el) => (el as HTMLElement).offsetParent !== null,
      ) as any[];
      const data = (plots[0]?.data ?? []) as any[];
      const trace = data.find((item) => item.name === traceName);
      return trace
        ? { type: trace.type, length: trace.x?.length ?? 0, mode: trace.mode }
        : null;
    }, name);

  await page.goto('/');
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });

  // 1. 2D 默认 180 显示采样；切换到原始网格后完整 240 列显示
  await expect.poll(contourXLength).toBe(180);
  await page.locator('#render-max-dim').selectOption('0');
  await expect.poll(contourXLength).toBe(240);
  await page.locator('#render-max-dim').selectOption('180');
  await expect.poll(contourXLength).toBe(180);

  // 2. 等值线从 99 条放开到 500 条，201 个非等距/细间隔值可送入 build_map
  await expect(page.getByText(/最多\s*500\s*条/)).toBeVisible();
  await expect(page.locator('#auto-count')).toHaveAttribute('max', '500');
  await page.locator('#level-expression').fill('200,0.2,240');
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuildExpr))
    .toBe('200,0.2,240');

  // 3. 插值网格从 100–1000 放开到 2–2000：40×60 可直接重绘
  await page.getByRole('button', { name: '插值', exact: true }).click();
  await page.locator('#grid-nx').fill('40');
  await page.locator('#grid-ny').fill('60');
  await expect(page.locator('#grid-nx')).toHaveAttribute('max', '2000');
  await page.getByRole('button', { name: '重绘', exact: true }).click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const calls = (window as any).__interpCalls;
        const last = calls.at(-1);
        return last ? { nx: last.nx, ny: last.ny } : null;
      }),
    )
    .toEqual({ nx: 40, ny: 60 });
  await page.getByRole('button', { name: '等值线', exact: true }).click();

  // 4. 功率数量从 200 放开到 2000，最优曲线采样密度可选 512
  await page.getByRole('button', { name: '曲线叠加…' }).click();
  const curveDialog = page.getByRole('dialog', { name: '自定义曲线叠加' });
  await curveDialog.locator('#power-mode-range').click();
  await curveDialog.locator('#power-start').fill('1');
  await curveDialog.locator('#power-step').fill('1');
  await curveDialog.locator('#power-end').fill('250');
  await expect(curveDialog.getByText(/将生成\s*250\s*个功率/)).toBeVisible();
  await curveDialog.locator('#optimal-samples').selectOption('512');
  await curveDialog.locator('#generate-optimal-curve').click();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const req = (window as any).__optimalRequests.at(-1);
        return req ? { count: req.powers.length, samples: req.samplesPerPower } : null;
      }),
    )
    .toEqual({ count: 250, samples: 512 });

  // 5. 曲线直接从文件完整载入 6000 个点（超过旧 5000 上限），自动关标记保持流畅
  await curveDialog.locator('#curve-name').fill('实测密曲线');
  await curveDialog.locator('#load-curve-file').click();
  await expect(curveDialog.getByText(/已解析\s*6000\s*个点/)).toBeVisible({ timeout: 15_000 });
  await expect(curveDialog.locator('#curve-markers')).not.toBeChecked();
  await curveDialog.getByRole('button', { name: '添加到叠加列表' }).click();
  await expect(curveDialog.getByText(/6000 点/)).toBeVisible();
  await curveDialog.getByRole('button', { name: '完成' }).click();
  await expect(curveDialog).toHaveCount(0);
  await expect
    .poll(() => traceInfo('实测密曲线'), { timeout: 20_000 })
    .toMatchObject({ type: 'scatter', length: 6000, mode: 'lines' });

  // 6. 落点从文件完整读取 6500 点（不再截断前 20000 行或限制 5000 点）
  await page.getByRole('button', { name: '导入落点' }).click();
  const overlayDialog = page.getByRole('dialog', { name: '实际落点叠加' });
  try {
    await overlayDialog.getByRole('button', { name: '选择文件' }).click({ timeout: 5000 });
  } catch (e: any) {
    console.log('CLICK LOG:', e.message);
  }
  await expect(overlayDialog.getByText(/已解析\s*6500\s*个落点/)).toBeVisible({
    timeout: 15_000,
  });
  await overlayDialog.getByRole('button', { name: '应用落点' }).click();
  await overlayDialog.waitFor({ state: 'detached' });
  await expect
    .poll(() => traceInfo('实际落点'), { timeout: 20_000 })
    .toMatchObject({ type: 'scatter', length: 6500 });
  await expect
    .poll(() => page.evaluate(() => (window as any).__textReads))
    .toContain('C:/logs/overlay-log.csv');
});
