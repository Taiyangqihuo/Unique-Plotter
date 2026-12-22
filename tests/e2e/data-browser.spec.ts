import { expect, test } from '@playwright/test';

test('data browser filters, sorts, and pages imported points', async ({ page }) => {
  await page.addInitScript(() => {
    const points = Array.from({ length: 60 }, (_, i) => ({
      x: 100 + i * 10,
      y: 10 + i * 2,
      z: 60 - i,
      wotMark: i === 0 ? 'start' : i === 59 ? 'end' : null,
      label: `pt${i + 1}`,
    }));
    const xs = [100, 690];
    const ys = [10, 128];
    const grid = { x: xs, y: ys, z: [60, 20, 40, 1], nx: 2, ny: 2 };
    const displayGrid = { ...grid };
    const hull: Array<[number, number]> = [
      [100, 10],
      [690, 10],
      [690, 128],
      [100, 128],
    ];
    const dataset = {
      id: 'ds_browser',
      sourceName: 'browser-demo.csv',
      points,
      xName: '转速rpm',
      xUnit: 'rpm',
      yName: '扭矩N.m',
      yUnit: 'N.m',
      zName: '油耗g/kwh',
      zUnit: 'g/kWh',
      extent: { xmin: 100, xmax: 690, ymin: 10, ymax: 128, zmin: 1, zmax: 60 },
    };
    const payload = {
      grid: displayGrid,
      hull,
      levels: [10, 20, 30, 40, 50, 60],
      bands: [],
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
      zmin: 1,
      zmax: 60,
      xName: dataset.xName,
      xUnit: dataset.xUnit,
      yName: dataset.yName,
      yUnit: dataset.yUnit,
      zName: dataset.zName,
      zUnit: dataset.zUnit,
    };

    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'browser-demo.csv';
          case 'preview_file':
            return ['x,y,z', '100,10,60'];
          case 'import_map':
            return dataset;
          case 'build_wot':
            return { name: 'WOT', x: [100, 690], y: [10, 128], labels: [] };
          case 'interpolate_grid':
            return { grid, displayGrid, hull };
          case 'build_map':
            return payload;
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  const browserButton = page.getByRole('button', { name: '数据浏览', exact: true });
  await expect(browserButton).toBeDisabled();

  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  await expect(page.locator('.js-plotly-plot').first()).toBeVisible({ timeout: 15_000 });
  await expect(browserButton).toBeEnabled();

  await browserButton.click();
  const dialog = page.getByRole('dialog', { name: '数据浏览器' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('button', { name: '下一页' })).toBeInViewport();
  await expect(page).toHaveScreenshot('e2e-data-browser.png', {
    maxDiffPixelRatio: 0.02,
  });
  const rows = dialog.locator('tbody tr');
  await expect(rows).toHaveCount(50);
  await expect(dialog.getByText('第 1 / 2 页')).toBeVisible();

  await dialog.getByRole('button', { name: '下一页' }).click();
  await expect(rows).toHaveCount(10);
  await expect(dialog.getByText('第 2 / 2 页')).toBeVisible();
  await dialog.getByRole('button', { name: '上一页' }).click();
  await expect(rows).toHaveCount(50);

  await dialog.getByLabel('X 最小值').fill('110');
  await dialog.getByLabel('X 最大值').fill('150');
  await expect(rows).toHaveCount(5);
  await expect(rows.first()).toContainText('pt2');

  await dialog.getByRole('button', { name: '清除筛选' }).click();
  await expect(rows).toHaveCount(50);
  await expect(rows.first()).toContainText('pt1');

  await dialog.getByRole('button', { name: '按 Z 排序' }).click();
  await expect(rows.first()).toContainText('pt60');
  await dialog.getByRole('button', { name: '按 Z 排序' }).click();
  await expect(rows.first()).toContainText('pt1');
  await expect(rows.first()).toContainText('起点');

  await dialog.getByRole('button', { name: '关闭数据浏览器' }).click();
  await expect(dialog).toHaveCount(0);
});
