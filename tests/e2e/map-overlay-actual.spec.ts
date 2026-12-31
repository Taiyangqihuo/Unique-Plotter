import { expect, test } from '@playwright/test';

test('overlays external engine operating points as scatter and bubble markers', async ({ page }) => {
  await page.addInitScript(() => {
    const hull: Array<[number, number]> = [
      [1000, 20],
      [5000, 20],
      [5000, 100],
      [1000, 100],
      [1000, 20],
    ];
    const dataset = {
      id: 'ds_engine_overlay',
      sourceName: 'engine-map.csv',
      points: [
        { x: 1500, y: 35, z: 330, wotMark: 'start', label: '源1' },
        { x: 3000, y: 70, z: 300, wotMark: null, label: '源2' },
        { x: 4500, y: 90, z: 280, wotMark: 'end', label: '源3' },
      ],
      xName: '转速rpm',
      xUnit: 'rpm',
      yName: '扭矩N.m',
      yUnit: 'N.m',
      zName: '有效燃油消耗率',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 5000, ymin: 20, ymax: 100, zmin: 280, zmax: 330 },
    };
    const grid = {
      x: [1000, 1800, 2600, 3400, 4200, 5000],
      y: [20, 36, 52, 68, 84, 100],
      z: Array.from({ length: 36 }, (_, i) => 330 - (i % 6) * 5 - Math.floor(i / 6) * 4),
      nx: 6,
      ny: 6,
    };
    const payload = {
      grid,
      hull,
      levels: [280, 290, 300, 310, 320, 330],
      bands: [280, 290, 300, 310, 320, 330].map((hi, i, all) => ({
        lo: i === 0 ? 270 : all[i - 1],
        hi,
        color: ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725', '#f8953f'][i],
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
      zmin: 270,
      zmax: 330,
      xName: dataset.xName,
      xUnit: dataset.xUnit,
      yName: dataset.yName,
      yUnit: dataset.yUnit,
      zName: dataset.zName,
      zUnit: dataset.zUnit,
    };

    let openCount = 0;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            openCount += 1;
            return openCount === 1 ? 'engine-map.csv' : 'C:/data/actual-operating-points.csv';
          case 'preview_file':
            return String(args?.path ?? '').includes('actual')
              ? [
                  '转速,扭矩,频次,标签',
                  '1500,30,2,低载',
                  '2500,70,10,中载',
                  '3500,85,5,高载',
                  '4500,80,1,极限',
                ]
              : ['x,y,z', '1500,35,330', '3000,70,300'];
          case 'read_text_file':
            return String(args?.path ?? '').includes('actual')
              ? [
                  '转速,扭矩,频次,标签',
                  '1500,30,2,低载',
                  '2500,70,10,中载',
                  '3500,85,5,高载',
                  '4500,80,1,极限',
                ].join('\n')
              : 'x,y,z\n1500,35,330';
          case 'import_map':
            return dataset;
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map':
            return payload;
          case 'build_wot':
            return { name: 'WOT', x: [1000, 5000], y: [20, 100], labels: [] };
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
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });

  await page.getByRole('button', { name: '导入落点' }).click();
  const dialog = page.getByRole('dialog', { name: '实际落点叠加' });
  await expect(dialog).toBeVisible();
  await dialog.getByRole('button', { name: '选择文件' }).click();
  await expect(dialog.locator('#overlay-points-text')).toHaveValue(/低载/);
  await expect(dialog.getByText(/已解析\s*4\s*个落点/)).toBeVisible();
  await dialog.getByRole('button', { name: '应用落点' }).click();
  await expect(dialog).toHaveCount(0);

  const showOverlay = page.getByRole('checkbox', { name: '显示实际落点（散点 / 气泡）' });
  await expect(showOverlay).toBeChecked();
  const overlayTrace = () =>
    page.evaluate(() => {
      const data = ((document.querySelector('.js-plotly-plot') as any)?.data ?? []) as any[];
      const trace = data.find((item) => item.name === '实际落点');
      if (!trace) return null;
      return {
        x: trace.x,
        y: trace.y,
        mode: trace.mode,
        markerSize: trace.marker?.size,
        text: trace.text,
      };
    });
  await expect
    .poll(async () => {
      const trace = await overlayTrace();
      return trace
        ? { x: trace.x, y: trace.y, mode: trace.mode, markerSize: trace.markerSize }
        : null;
    })
    .toEqual({
      x: [1500, 2500, 3500, 4500],
      y: [30, 70, 85, 80],
      mode: 'markers',
      markerSize: 8,
    });
  const scatterText = await overlayTrace();
  expect(scatterText?.text?.[0]).toContain('低载');
  expect(scatterText?.text?.[1]).toContain('尺寸: 10');
  await expect(page).toHaveScreenshot('e2e-overlay-scatter.png', {
    maxDiffPixelRatio: 0.02,
  });

  await page.locator('#overlay-mode').selectOption('bubble');
  await expect
    .poll(() =>
      page.evaluate(() => {
        const data = ((document.querySelector('.js-plotly-plot') as any)?.data ?? []) as any[];
        const trace = data.find((item) => item.name === '实际落点');
        const size = trace?.marker?.size;
        return Array.isArray(size)
          ? { length: size.length, max: Math.max(...size), min: Math.min(...size), second: size[1], last: size[3] }
          : null;
      }),
    )
    .toEqual({ length: 4, max: 28, min: 6, second: 28, last: 6 });
  await expect(page).toHaveScreenshot('e2e-overlay-bubble.png', {
    maxDiffPixelRatio: 0.02,
  });

  await showOverlay.uncheck();
  await expect.poll(async () => (await overlayTrace()) === null).toBe(true);
  await showOverlay.check();
  await expect.poll(async () => (await overlayTrace()) !== null).toBe(true);
});
