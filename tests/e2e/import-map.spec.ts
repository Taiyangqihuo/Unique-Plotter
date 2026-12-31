import { expect, test } from '@playwright/test';

test('imports data and renders the map without opening interpolation tab', async ({ page }) => {
  await page.addInitScript(() => {
    const xs = Array.from({ length: 30 }, (_, i) => 800 + i * 180);
    const ys = Array.from({ length: 30 }, (_, j) => 20 + j * 3.5);
    const z = Array.from({ length: 900 }, (_, i) => {
      const col = i % 30;
      const row = Math.floor(i / 30);
      if (col < 5 && row > 24) return null;
      return 210 + col * 5 + row * 2;
    });
    const grid = { x: xs, y: ys, z, nx: 30, ny: 30 };
    const displayGrid = {
      x: xs,
      y: ys,
      z: z.map((v) => (v === null ? 250 : v)),
      nx: 30,
      ny: 30,
    };
    const hull: Array<[number, number]> = [
      [1300, 20],
      [5500, 20],
      [6000, 110],
      [1400, 110],
    ];
    const dataset = {
      id: 'ds_mock',
      sourceName: '发动机万有特性.csv',
      points: [
        { x: 1800, y: 35, z: 372.2, wotMark: null, label: '2' },
        { x: 3400, y: 68, z: 224.2, wotMark: null, label: '60' },
        { x: 5000, y: 90, z: 288.5, wotMark: null, label: '129' },
      ],
      xName: '转速rpm',
      xUnit: '',
      yName: '扭矩N.m',
      yUnit: '',
      zName: '油耗g/kwh',
      zUnit: '',
      extent: { xmin: 1200, xmax: 6000, ymin: 20.36, ymax: 127.4, zmin: 210.1, zmax: 451.2 },
    };
    const levels = [210, 240, 270, 300, 330, 360, 390, 420, 450];
    const colors = ['#440154', '#31688e', '#35b779', '#fde725', '#f8953f', '#b63679'];
    const payload = {
      grid: displayGrid,
      hull,
      levels,
      bands: levels.concat([460]).map((hi, i, all) => ({
        lo: i === 0 ? 210 : all[i - 1],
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
      labelFormat: '.0f',
      line: { color: '#2b2b2b', width: 1, smoothing: 0 },
      wotLine: [],
      wotLabels: [],
      zmin: 210,
      zmax: 460,
      xName: dataset.xName,
      xUnit: 'rpm',
      yName: dataset.yName,
      yUnit: 'N.m',
      zName: dataset.zName,
      zUnit: 'g/kWh',
    };

    (window as any).__calls = [];
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        (window as any).__calls.push(cmd);
        if (cmd === 'write_export') {
          (window as any).__exportArgs = args;
          return undefined;
        }
        switch (cmd) {
          case 'plugin:dialog|open':
            return '发动机万有特性.csv';
          case 'preview_file':
            return ['转速rpm,扭矩N.m,油耗g/kwh', '6000,117.87,268.5'];
          case 'import_map':
            return dataset;
          case 'build_wot':
            return { name: 'WOT', x: [1200, 3000, 6000], y: [20.36, 116.55, 117.87], labels: [] };
          case 'interpolate_grid': {
            (window as any).__lastInterpOptions = args?.options;
            const shift =
              (args?.options?.nx === 120 ? 2 : 0) +
              (args?.options?.method === 'rbfThinPlate' ? 1 : 0);
            const nextGrid =
              shift === 0
                ? grid
                : { ...grid, z: grid.z.map((v: number | null) => (v === null ? null : v + shift)) };
            const nextDisplayGrid =
              shift === 0
                ? displayGrid
                : { ...displayGrid, z: displayGrid.z.map((v: number) => v + shift) };
            return { grid: nextGrid, displayGrid: nextDisplayGrid, hull };
          }
          case 'build_map':
            return payload;
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  await expect(page.getByRole('heading', { name: '等值线与标签' })).toBeVisible();

  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();

  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
  await expect(page.getByText('导入数据并生成网格后显示等值线或曲面图')).toHaveCount(0);
  await expect(page.getByText('Autoscale')).toBeVisible();
  await page.waitForTimeout(1200);
  const summarize = async () => {
    const calls = await page.evaluate(() => (window as any).__calls as string[]);
    return calls.reduce<Record<string, number>>((acc, cmd) => {
      acc[cmd] = (acc[cmd] ?? 0) + 1;
      return acc;
    }, {});
  };
  const afterImport = await summarize();
  expect(afterImport.interpolate_grid).toBe(1);
  expect(afterImport.build_map).toBe(1);
  expect(afterImport.build_wot).toBe(1);

  const hoverOnGaps = await page.evaluate(
    () => (document.querySelector('.js-plotly-plot') as any)?.data?.[0]?.hoverongaps,
  );
  expect(hoverOnGaps).toBe(false);
  const coverCount = () =>
    page.evaluate(
      () =>
        ((document.querySelector('.js-plotly-plot') as any)?.data ?? []).filter(
          (trace: any) => trace.type === 'scatter' && trace.fill === 'toself',
        ).length,
    );
  await expect.poll(coverCount).toBe(4);
  await expect(page).toHaveScreenshot('e2e-import-map-hull-clip.png', {
    maxDiffPixelRatio: 0.02,
  });

  const hoverPoints = await page.evaluate(() => {
    const gd = document.querySelector('.js-plotly-plot') as any;
    const rect = gd.getBoundingClientRect();
    const fl = gd._fullLayout;
    const toClient = (x: number, y: number) => ({
      x: rect.left + fl.xaxis._offset + fl.xaxis.l2p(x),
      y: rect.top + fl.yaxis._offset + fl.yaxis.l2p(y),
    });
    return { gap: toClient(1200, 110), filled: toClient(3500, 50) };
  });
  await page.mouse.move(hoverPoints.filled.x, hoverPoints.filled.y);
  await expect.poll(() => page.locator('.hoverlayer .hovertext').count()).toBeGreaterThan(0);
  await page.mouse.move(hoverPoints.gap.x, hoverPoints.gap.y);
  await expect.poll(() => page.locator('.hoverlayer .hovertext').count()).toBe(0);

  await page.getByLabel('显示实测散点（数据集原始点）').check();
  await page.getByLabel('标记 Z 极值点（min / max）').check();
  await expect
    .poll(() =>
      page.evaluate(() => {
        const gd = document.querySelector('.js-plotly-plot') as any;
        const data = (gd?.data ?? []) as any[];
        const scatter = data.find((trace) => trace.name === '实测点');
        const extremes = data
          .filter((trace) => trace.name === '极小值' || trace.name === '极大值')
          .map((trace) => trace.name);
        const points = gd?.querySelectorAll('g[class*="scatterlayer"] path.point')?.length ?? 0;
        const labels = Array.from(
          gd?.querySelectorAll('g[class*="scatterlayer"] text') ?? [],
        ).map((node: any) => node.textContent);
        return { count: scatter?.x?.length ?? 0, extremes, points, labels };
      }),
    )
    .toEqual({
      count: 3,
      extremes: ['极小值', '极大值'],
      points: 5,
      labels: ['min 224', 'max 372'],
    });
  await expect(page).toHaveScreenshot('e2e-map-overlay.png', {
    maxDiffPixelRatio: 0.02,
  });

  await page.getByRole('button', { name: '插值' }).click();
  await page.waitForTimeout(500);
  await page.locator('#grid-method').selectOption('rbfThinPlate');
  const afterInterpTab = await summarize();
  expect(afterInterpTab.interpolate_grid).toBe(1);
  expect(afterInterpTab.build_map).toBe(1);

  await page.locator('#grid-nx').fill('120');
  await page.waitForTimeout(400);
  const afterDraft = await summarize();
  expect(afterDraft.interpolate_grid).toBe(1);
  expect(afterDraft.build_map).toBe(1);

  await page.getByRole('button', { name: '重绘' }).click();
  await expect
    .poll(async () => (await summarize()).interpolate_grid, { timeout: 5_000 })
    .toBe(2);
  await expect
    .poll(async () => (await summarize()).build_map, { timeout: 5_000 })
    .toBe(2);
  const lastInterpOptions = await page.evaluate(() => (window as any).__lastInterpOptions);
  expect(lastInterpOptions.nx).toBe(120);
  expect(lastInterpOptions.method).toBe('rbfThinPlate');

  await expect.poll(coverCount).toBe(4);
  await page.getByRole('button', { name: '导出', exact: true }).click();
  await page.getByRole('button', { name: '导出 PNG' }).click();
  await expect
    .poll(() => page.evaluate(() => Boolean((window as any).__exportArgs)))
    .toBe(true);
  const pixels = await page.evaluate(async () => {
    const gd = document.querySelector('.js-plotly-plot') as any;
    const fl = gd._fullLayout;
    const dataUrl = (window as any).__exportArgs.dataUrl as string;
    const img = new Image();
    img.src = dataUrl;
    await img.decode();
    const canvas = document.createElement('canvas');
    canvas.width = img.naturalWidth;
    canvas.height = img.naturalHeight;
    const ctx = canvas.getContext('2d')!;
    ctx.drawImage(img, 0, 0);
    const sx = img.naturalWidth / gd.clientWidth;
    const sy = img.naturalHeight / gd.clientHeight;
    const sample = (x: number, y: number) => {
      const px = Math.round((fl.xaxis._offset + fl.xaxis.l2p(x)) * sx);
      const py = Math.round((fl.yaxis._offset + fl.yaxis.l2p(y)) * sy);
      return Array.from(ctx.getImageData(px, py, 1, 1).data);
    };
    return { inside: sample(3500, 50), outside: sample(1200, 110) };
  });
  expect(pixels.inside[3]).toBe(255);
  expect(pixels.inside[0] === 255 && pixels.inside[1] === 255 && pixels.inside[2] === 255).toBe(
    false,
  );
  expect(pixels.outside).toEqual([255, 255, 255, 255]);

  await page.evaluate(() => {
    (window as any).__exportArgs = null;
  });
  await page.getByRole('button', { name: '导出', exact: true }).click();
  await page.getByRole('button', { name: '导出 SVG' }).click();
  await expect
    .poll(() => page.evaluate(() => Boolean((window as any).__exportArgs)))
    .toBe(true);
  const svgDataUrl = await page.evaluate(
    () => (window as any).__exportArgs.dataUrl as string,
  );
  expect(svgDataUrl.startsWith('data:image/svg+xml;base64,')).toBe(true);
});
