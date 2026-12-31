import { expect, test } from '@playwright/test';

test('contour line dash, label visibility and label size persist across fallback and project save', async ({
  page,
}) => {
  await page.addInitScript(() => {
    const grid = {
      x: [1000, 2000, 3000, 4000, 5000, 6000],
      y: [20, 40, 60, 80, 100, 120],
      z: [
        275, 281, 287, 293, 299, 305, 279, 285, 291, 297, 303, 309, 283, 289, 295, 301, 307, 313,
        287, 293, 299, 305, 311, 317, 291, 297, 303, 309, 315, 321, 295, 301, 307, 313, 319, 325,
      ],
      nx: 6,
      ny: 6,
    };
    const hull: Array<[number, number]> = [
      [1000, 20],
      [6000, 20],
      [6000, 120],
      [1000, 120],
      [1000, 20],
    ];
    const dataset = {
      id: 'ds_contour_style',
      sourceName: 'contour-style.csv',
      points: [
        { x: 1000, y: 20, z: 275, wotMark: null, label: null },
        { x: 6000, y: 120, z: 325, wotMark: null, label: null },
      ],
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
      extent: { xmin: 1000, xmax: 6000, ymin: 20, ymax: 120, zmin: 275, zmax: 325 },
    };

    const basePayload = {
      grid,
      hull,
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
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName: '比油耗',
      zUnit: 'g/kWh',
    };
    const colors = ['#440154', '#3b528b', '#21918c', '#5ec962', '#fde725'];

    const equidistantPayload = {
      ...basePayload,
      levels: [280, 290, 300, 310, 320],
      bands: [290, 300, 310, 320, 330].map((hi, i) => ({
        lo: 280 + i * 10,
        hi,
        color: colors[i],
      })),
      zmin: 275,
      zmax: 330,
    };
    const nonEquidistantPayload = {
      ...basePayload,
      levels: [280, 295, 305, 335],
      bands: [
        { lo: 270, hi: 280, color: colors[0] },
        { lo: 280, hi: 295, color: colors[1] },
        { lo: 295, hi: 305, color: colors[2] },
        { lo: 305, hi: 335, color: colors[3] },
      ],
      zmin: 270,
      zmax: 340,
    };

    (window as any).__lastBuildExpr = '';
    (window as any).__savedProject = null;
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'preview_file':
            return ['x,y,z', '1000,20,275'];
          case 'import_map':
            return dataset;
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map': {
            const expr = String(args.request.levelExpression ?? '');
            (window as any).__lastBuildExpr = expr;
            return expr === '270,285,295,310,335' ? nonEquidistantPayload : equidistantPayload;
          }
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          case 'save_project':
            (window as any).__savedProject = { manifest: args.manifest, files: args.files };
            return undefined;
          case 'load_project': {
            const saved = (window as any).__savedProject;
            return { manifest: saved.manifest, files: saved.files };
          }
          default:
            return undefined;
        }
      },
    };
  });

  const contourTraces = () =>
    page.evaluate(() => {
      const plots = Array.from(document.querySelectorAll('.js-plotly-plot')).filter(
        (el) => (el as HTMLElement).offsetParent !== null,
      ) as any[];
      const data = (plots[0]?.data ?? []) as any[];
      return data
        .filter((trace) => trace.type === 'contour')
        .map((trace) => ({
          kind: trace.contours?.type ?? null,
          op: trace.contours?.operation ?? null,
          showlabels: trace.contours?.showlabels ?? null,
          showlines: trace.contours?.showlines ?? null,
          dash: trace.line?.dash ?? null,
          labelSize: trace.contours?.labelfont?.size ?? null,
        }));
    });

  await page.goto('/');
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.locator('#import-path').fill('C:/data/contour-style.csv');
  await page.getByRole('button', { name: '预览', exact: true }).click();
  await expect(page.getByRole('dialog').getByText(/已读取/)).toBeVisible();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });

  // 默认外观：实线、标签显示、字号 11
  await expect
    .poll(() => contourTraces())
    .toMatchObject([{ kind: 'levels', showlabels: true, labelSize: 11 }]);
  const initial = await contourTraces();
  expect(initial[0].dash).toBe('solid');

  // 修改线型、标签显隐与字号
  await page.locator('#contour-line-dash').selectOption('dash');
  await expect.poll(async () => (await contourTraces())[0]?.dash).toBe('dash');
  await page.locator('#contour-show-labels').uncheck();
  await expect.poll(async () => (await contourTraces())[0]?.showlabels).toBe(false);
  await page.locator('#contour-label-size').fill('16');
  await page.locator('#contour-show-labels').check();
  await expect
    .poll(async () => {
      const trace = (await contourTraces())[0];
      return trace ? { showlabels: trace.showlabels, labelSize: trace.labelSize } : null;
    })
    .toEqual({ showlabels: true, labelSize: 16 });

  // 非等距回退路径同样应用线型与标签设置
  await page.locator('#level-expression').fill('270,285,295,310,335');
  await expect
    .poll(() => page.evaluate(() => (window as any).__lastBuildExpr))
    .toBe('270,285,295,310,335');
  await expect.poll(async () => (await contourTraces()).length).toBe(4);
  const fallbackTraces = await contourTraces();
  expect(fallbackTraces.every((trace) => trace.dash === 'dash')).toBe(true);
  expect(fallbackTraces[0]).toMatchObject({
    kind: 'constraint',
    op: '<',
    showlabels: false,
    showlines: false,
  });
  for (const trace of fallbackTraces.slice(1)) {
    expect(trace).toMatchObject({
      kind: 'constraint',
      op: '>',
      showlabels: true,
      labelSize: 16,
    });
  }

  // 工程保存写入新样式字段，打开工程后恢复
  await page.getByRole('button', { name: '工程', exact: true }).click();
  const projectDialog = page.getByRole('dialog', { name: '工程文件' });
  await projectDialog.getByRole('button', { name: '保存工程' }).click();
  await projectDialog.waitFor({ state: 'detached' });
  const savedMap = await page.evaluate(() => {
    const manifest = JSON.parse((window as any).__savedProject.manifest);
    return manifest.maps[0];
  });
  expect({
    lineDash: savedMap.lineDash,
    showContourLabels: savedMap.showContourLabels,
    contourLabelSize: savedMap.contourLabelSize,
  }).toEqual({ lineDash: 'dash', showContourLabels: true, contourLabelSize: 16 });

  await page.locator('#contour-line-dash').selectOption('solid');
  await page.locator('#contour-show-labels').uncheck();
  await page.locator('#contour-label-size').fill('10');
  await page.getByRole('button', { name: '工程', exact: true }).click();
  await projectDialog.getByRole('button', { name: '打开工程' }).click();
  await projectDialog.waitFor({ state: 'detached' });
  await expect(page.locator('#contour-line-dash')).toHaveValue('dash');
  await expect(page.locator('#contour-show-labels')).toBeChecked();
  await expect(page.locator('#contour-label-size')).toHaveValue('16');
});
