import { expect, test } from '@playwright/test';

test('overlay management, per-view isolation, project persistence and native save export', async ({
  page,
}) => {
  await page.addInitScript(() => {
    const xs = [1000, 1800, 2600, 3400, 4200, 5000];
    const ys = [20, 36, 52, 68, 84, 100];
    const grid = {
      x: xs,
      y: ys,
      z: Array.from({ length: 36 }, (_, i) => 330 - (i % 6) * 5 - Math.floor(i / 6) * 4),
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
    const makePayload = (zName: string) => ({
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
      xName: '转速',
      xUnit: 'rpm',
      yName: '扭矩',
      yUnit: 'N·m',
      zName,
      zUnit: 'g/kWh',
    });

    (window as any).__openCount = 0;
    (window as any).__nextSavePath = 'C:/exports/chosen-map.svg';
    (window as any).__exports = [];
    (window as any).__savedProject = null;

    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string, args?: any) => {
        switch (cmd) {
          case 'plugin:dialog|open': {
            (window as any).__openCount += 1;
            const n = (window as any).__openCount;
            if (n === 1) return 'C:/data/map-a.csv';
            if (n === 2) return 'C:/data/map-b.csv';
            return 'C:/projects/saved.umap';
          }
          case 'plugin:dialog|save':
            return (window as any).__nextSavePath;
          case 'preview_file':
            return ['x,y,z', '1000,20,300'];
          case 'import_map': {
            const path = String(args?.path ?? '');
            return path.includes('map-b')
              ? makeDataset('ds_b', 'map-b.csv')
              : makeDataset('ds_a', 'map-a.csv');
          }
          case 'interpolate_grid':
            return { grid, displayGrid: grid, hull };
          case 'build_map':
            return makePayload('比油耗');
          case 'build_wot':
            return { name: 'WOT', x: [], y: [], labels: [] };
          case 'list_colormaps':
            return {};
          case 'save_project':
            (window as any).__savedProject = {
              path: args.path,
              manifest: args.manifest,
              files: args.files,
            };
            return undefined;
          case 'load_project': {
            const saved = (window as any).__savedProject;
            return { manifest: saved.manifest, files: saved.files };
          }
          case 'write_export': {
            if (String(args.path).includes('fail')) {
              throw new Error('磁盘写入被拒绝');
            }
            (window as any).__exports.push({ path: args.path, dataUrl: args.dataUrl });
            return undefined;
          }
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
        x: trace.x,
        mode: trace.mode,
        text: trace.text,
        hovertext: trace.hovertext,
        color: trace.line?.color,
        showlegend: trace.showlegend,
      };
    }, name);

  await page.goto('/');
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });

  // 1. 带 label 的手动曲线 + 图上标签
  await page.getByRole('button', { name: '曲线叠加…' }).click();
  const curveDialog = page.getByRole('dialog', { name: '自定义曲线叠加' });
  await curveDialog.locator('#curve-name').fill('工况连线A');
  await curveDialog.locator('#curve-text').fill('1500,40,怠速\n3000,80,常用');
  await curveDialog.locator('#curve-labels').check();
  await curveDialog.getByRole('button', { name: '添加到叠加列表' }).click();
  await curveDialog.getByRole('button', { name: '完成' }).click();
  await expect(curveDialog).toHaveCount(0);
  await expect
    .poll(async () => {
      const t = await traceByName('工况连线A');
      return t ? { mode: t.mode, text: t.text } : null;
    })
    .toEqual({ mode: 'lines+markers+text', text: ['怠速', '常用'] });

  // 2. 落点导入、图上标签与追加合并
  await page.getByRole('button', { name: '导入落点' }).click();
  let overlayDialog = page.getByRole('dialog', { name: '实际落点叠加' });
  await overlayDialog.locator('#overlay-points-text').fill('1500,30,2,低载\n2500,70,10,中载');
  await overlayDialog.getByRole('button', { name: '应用落点' }).click();
  await overlayDialog.waitFor({ state: 'detached' });

  await page.getByRole('checkbox', { name: '在图上显示落点文字标签' }).check();
  await expect
    .poll(async () => {
      const t = await traceByName('实际落点');
      return t ? { mode: t.mode, text: t.text, hover: t.hovertext?.[0] } : null;
    })
    .toEqual({ mode: 'markers+text', text: ['低载', '中载'], hover: '标签: 低载<br>尺寸: 2' });

  await page.getByRole('button', { name: '编辑落点' }).click();
  overlayDialog = page.getByRole('dialog', { name: '实际落点叠加' });
  await overlayDialog.locator('#overlay-points-text').fill('4000,90,5,高载');
  await overlayDialog.locator('#overlay-append').check();
  await overlayDialog.getByRole('button', { name: '应用落点' }).click();
  await overlayDialog.waitFor({ state: 'detached' });
  await expect
    .poll(async () => (await traceByName('实际落点'))?.x)
    .toEqual([1500, 2500, 4000]);

  // 3. 侧栏单条曲线显隐 / 颜色 / 标签 / 图例控制
  const curveVisibility = page.getByRole('checkbox', { name: '显示叠加曲线 工况连线A' });
  await curveVisibility.uncheck();
  await expect.poll(() => traceByName('工况连线A')).toBeNull();
  await curveVisibility.check();
  await expect.poll(() => traceByName('工况连线A')).not.toBeNull();

  await page.getByRole('button', { name: '切换曲线标签 工况连线A' }).click();
  await expect.poll(async () => (await traceByName('工况连线A'))?.mode).toBe('lines+markers');
  await page.getByRole('button', { name: '切换曲线标签 工况连线A' }).click();
  await expect
    .poll(async () => (await traceByName('工况连线A'))?.mode)
    .toBe('lines+markers+text');

  const colorInput = page.getByLabel('设置曲线颜色 工况连线A');
  await colorInput.evaluate((el) => {
    (el as HTMLInputElement).value = '#123456';
    el.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await expect.poll(async () => (await traceByName('工况连线A'))?.color).toBe('#123456');

  await page.getByRole('checkbox', { name: '在图例中显示叠加层（落点 / 曲线）' }).check();
  await expect.poll(async () => (await traceByName('实际落点'))?.showlegend).toBe(true);
  await expect.poll(async () => (await traceByName('工况连线A'))?.showlegend).toBe(true);

  // 4. 导入第二张图：落点与曲线不串扰；切回原图后恢复
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.getByRole('tab', { name: /切换到图件 map-b\.csv/ })).toHaveAttribute(
    'aria-selected',
    'true',
  );
  await expect.poll(() => traceByName('实际落点')).toBeNull();
  await expect.poll(() => traceByName('工况连线A')).toBeNull();
  await expect(page.getByRole('checkbox', { name: '显示实际落点（散点 / 气泡）' })).not.toBeChecked();

  await page.getByRole('tab', { name: /切换到图件 map-a\.csv/ }).click();
  await expect.poll(async () => (await traceByName('实际落点'))?.x).toEqual([1500, 2500, 4000]);
  await expect.poll(async () => (await traceByName('工况连线A'))?.color).toBe('#123456');
  await expect(page.getByRole('checkbox', { name: '在图上显示落点文字标签' })).toBeChecked();

  // 5. 工程保存包含叠加层；清空后通过原生“选择已有工程…”恢复
  await page.getByRole('button', { name: '工程', exact: true }).click();
  const projectDialog = page.getByRole('dialog', { name: '工程文件' });
  await projectDialog.getByRole('button', { name: '保存工程' }).click();
  await projectDialog.waitFor({ state: 'detached' });
  await expect.poll(() => page.evaluate(() => Boolean((window as any).__savedProject))).toBe(true);

  await page.getByRole('button', { name: '移除叠加曲线 工况连线A' }).click();
  await page.getByRole('button', { name: '清除当前图件落点' }).click();
  await expect.poll(() => traceByName('实际落点')).toBeNull();
  await expect.poll(() => traceByName('工况连线A')).toBeNull();

  await page.getByRole('button', { name: '工程', exact: true }).click();
  await projectDialog.getByRole('button', { name: '选择已有工程…' }).click();
  await projectDialog.waitFor({ state: 'detached' });
  await expect.poll(async () => (await traceByName('实际落点'))?.x).toEqual([1500, 2500, 4000]);
  await expect
    .poll(async () => (await traceByName('实际落点'))?.text)
    .toEqual(['低载', '中载', '高载']);
  await expect
    .poll(async () => {
      const t = await traceByName('工况连线A');
      return t ? { mode: t.mode, color: t.color, showlegend: t.showlegend } : null;
    })
    .toEqual({ mode: 'lines+markers+text', color: '#123456', showlegend: true });

  // 6. 原生另存浏览 + 自动扩展名 + 导出失败内联提示
  await page.getByRole('button', { name: '导出', exact: true }).click();
  const exportDialog = page.getByRole('dialog', { name: '导出页面' });
  await exportDialog.getByRole('button', { name: '浏览…' }).click();
  await expect(exportDialog.locator('#export-file-path')).toHaveValue('C:/exports/chosen-map.svg');
  await exportDialog.getByRole('button', { name: '导出 PNG' }).click();
  await exportDialog.waitFor({ state: 'detached' });
  await expect
    .poll(() => page.evaluate(() => (window as any).__exports.at(-1)?.path))
    .toBe('C:/exports/chosen-map.png');

  await page.getByRole('button', { name: '导出', exact: true }).click();
  await exportDialog.locator('#export-file-path').fill('C:/exports/fail.png');
  await exportDialog.getByRole('button', { name: '导出 PNG' }).click();
  await expect(exportDialog.getByRole('alert')).toContainText('磁盘写入被拒绝');
  await expect(exportDialog).toBeVisible();
});
