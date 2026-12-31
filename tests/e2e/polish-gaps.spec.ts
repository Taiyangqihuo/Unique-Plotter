import { expect, test } from '@playwright/test';

test('3D overlays, per-view scatter/extrema state and overlay draft reset', async ({ page }) => {
  await page.addInitScript(() => {
    const xs = [1000, 1800, 2600, 3400, 4200, 5000];
    const ys = [20, 36, 52, 68, 84, 100];
    const grid = {
      x: xs,
      y: ys,
      z: ys.flatMap((_, row) => xs.map((_, col) => 330 - col * 5 - row * 4)),
      nx: 6,
      ny: 6,
    };
    const hull: Array<[number, number]> = [
      [1000, 20],
      [5000, 20],
      [5000, 100],
      [1000, 100],
      [1000, 20],
    ];
    const makeDataset = (id: string, sourceName: string) => ({
      id,
      sourceName,
      points: [
        { x: 1500, y: 35, z: 330, wotMark: null, label: null },
        { x: 3000, y: 70, z: 300, wotMark: null, label: null },
        { x: 4500, y: 90, z: 280, wotMark: null, label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 5000, ymin: 20, ymax: 100, zmin: 280, zmax: 330 },
    });
    const payload = {
      grid,
      hull,
      levels: [280, 290, 300, 310, 320, 330],
      bands: [290, 300, 310, 320, 330].map((hi, i) => ({
        lo: 280 + i * 10,
        hi,
        color: ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725'][i],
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
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
    };
    const surface = {
      x: xs,
      y: ys,
      z: ys.map((_, row) => xs.map((_, col) => 330 - col * 5 - row * 4)),
      colorscale: [
        [0, '#440154'],
        [1, '#fde725'],
      ],
      kind: 'colorGradient',
      color: '#3b82f6',
      barWidthPct: 0.8,
      showSpikes: false,
      reverse: false,
      zmin: 280,
      zmax: 330,
    };

    (window as any).__openCount = 0;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open': {
            (window as any).__openCount += 1;
            const n = (window as any).__openCount;
            if (n === 1) return 'C:/data/polish-a.csv';
            if (n === 2) return 'C:/data/polish-points.csv';
            return 'C:/data/polish-b.csv';
          }
          case 'read_text_file':
            return String(args?.path ?? '').includes('polish-points')
              ? 'x,y,size,label\n1500,30,2,低载\n2500,70,10,中载\n3500,85,5,高载\n'
              : '';
          case 'preview_file':
            return ['x,y,z', '1500,35,330'];
          case 'import_map': {
            const path = String(args?.path ?? '');
            return path.includes('polish-b')
              ? makeDataset('ds_b', 'polish-b.csv')
              : makeDataset('ds_a', 'polish-a.csv');
          }
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map':
            return payload;
          case 'build_surface':
            return surface;
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          default:
            return undefined;
        }
      },
    };
  });

  const traceByName = (name: string) =>
    page.evaluate((traceName) => {
      const plots = Array.from(document.querySelectorAll('.js-plotly-plot')).filter(
        (el) => (el as HTMLElement).offsetParent !== null,
      ) as any[];
      const data = (plots[0]?.data ?? []) as any[];
      const trace = data.find((item) => item.name === traceName);
      if (!trace) return null;
      return {
        type: trace.type,
        x: trace.x,
        z: trace.z,
        mode: trace.mode,
        color: trace.line?.color,
        showlegend: trace.showlegend,
      };
    }, name);

  await page.goto('/');
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });

  // A 图：从文件载入落点，记录来源名；添加带标签曲线，开启实测散点 + 极值 + 图例
  await page.getByRole('button', { name: '导入落点' }).click();
  let overlayDialog = page.getByRole('dialog', { name: '实际落点叠加' });
  await overlayDialog.getByRole('button', { name: '选择文件' }).click();
  await expect(overlayDialog.getByText(/已解析\s*3\s*个落点/)).toBeVisible();
  await overlayDialog.getByRole('button', { name: '应用落点' }).click();
  await overlayDialog.waitFor({ state: 'detached' });
  await expect(page.getByText('polish-points.csv')).toBeVisible();

  await page.getByRole('button', { name: '曲线叠加…' }).click();
  const curveDialog = page.getByRole('dialog', { name: '自定义曲线叠加' });
  await curveDialog.locator('#curve-name').fill('三维曲线');
  await curveDialog.locator('#curve-text').fill('1500,40,起点\n3000,80,终点');
  await curveDialog.locator('#curve-labels').check();
  await curveDialog.getByRole('button', { name: '添加到叠加列表' }).click();
  await curveDialog.getByRole('button', { name: '完成' }).click();
  await curveDialog.waitFor({ state: 'detached' });

  const scatterToggle = page.getByLabel('显示实测散点（数据集原始点）');
  const extremeToggle = page.getByLabel('标记 Z 极值点（min / max）');
  await scatterToggle.check();
  await extremeToggle.check();
  await page.getByRole('checkbox', { name: '在图例中显示叠加层（落点 / 曲线）' }).check();
  await expect
    .poll(() =>
      page.evaluate(
        () => ((document.querySelector('.js-plotly-plot') as any)?._fullLayout?.showlegend ?? null),
      ),
    )
    .toBe(true);

  // 导入 B 图：散点 / 极值 / 落点来源名不串；落点弹窗草稿不带入
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.getByRole('tab', { name: /切换到图件 polish-b\.csv/ })).toHaveAttribute(
    'aria-selected',
    'true',
  );
  await expect(scatterToggle).not.toBeChecked();
  await expect(extremeToggle).not.toBeChecked();
  await expect(page.getByText('polish-points.csv')).toHaveCount(0);

  await page.getByRole('button', { name: '导入落点' }).click();
  overlayDialog = page.getByRole('dialog', { name: '实际落点叠加' });
  await expect(overlayDialog.locator('#overlay-points-text')).toHaveValue('');
  await overlayDialog.getByRole('button', { name: '取消' }).click();
  await overlayDialog.waitFor({ state: 'detached' });

  // 回到 A 图：状态恢复；编辑落点回填当前点位而非其他图件草稿
  await page.getByRole('tab', { name: /切换到图件 polish-a\.csv/ }).click();
  await expect(scatterToggle).toBeChecked();
  await expect(extremeToggle).toBeChecked();
  await expect(page.getByText('polish-points.csv')).toBeVisible();
  await page.getByRole('button', { name: '编辑落点' }).click();
  overlayDialog = page.getByRole('dialog', { name: '实际落点叠加' });
  await expect(overlayDialog.locator('#overlay-points-text')).toHaveValue(
    /1500,30,2,低载[\s\S]*2500,70,10,中载[\s\S]*3500,85,5,高载/,
  );
  await overlayDialog.getByRole('button', { name: '取消' }).click();
  await overlayDialog.waitFor({ state: 'detached' });

  // 3D：落点与叠加曲线贴合曲面高度显示，单条显隐在 3D 同样生效
  await page.getByRole('button', { name: '3D', exact: true }).click();
  await expect
    .poll(() => traceByName('实际落点'), { timeout: 15_000 })
    .toMatchObject({ type: 'scatter3d', x: [1500, 2500, 3500], showlegend: true });
  const overlay3d = await traceByName('实际落点');
  expect(overlay3d?.z).toHaveLength(3);
  expect((overlay3d?.z ?? []).every((value: number) => Number.isFinite(value))).toBe(true);

  await expect
    .poll(() => traceByName('三维曲线'))
    .toMatchObject({
      type: 'scatter3d',
      x: [1500, 3000],
      mode: 'lines+markers+text',
      color: '#e11d48',
      showlegend: true,
    });
  const curve3d = await traceByName('三维曲线');
  expect(curve3d?.z).toHaveLength(2);
  expect((curve3d?.z ?? []).every((value: number) => Number.isFinite(value))).toBe(true);
  const layout3d = await page.evaluate(
    () => ((document.querySelector('.js-plotly-plot') as any)?._fullLayout?.showlegend ?? null),
  );
  expect(layout3d).toBe(true);

  const curveVisibility = page.getByRole('checkbox', { name: '显示叠加曲线 三维曲线' });
  await curveVisibility.uncheck();
  await expect.poll(() => traceByName('三维曲线')).toBeNull();
  await curveVisibility.check();
  await expect.poll(() => traceByName('三维曲线')).not.toBeNull();

  await page.getByRole('button', { name: '2D', exact: true }).click();
  await expect
    .poll(() => traceByName('三维曲线'))
    .toMatchObject({ type: 'scatter', mode: 'lines+markers+text' });
});
