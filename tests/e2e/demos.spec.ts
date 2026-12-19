import { expect, test } from '@playwright/test';

const plotTraceCount = (page: import('@playwright/test').Page) =>
  page.evaluate(() => (document.querySelector('.js-plotly-plot') as any)?.data?.length ?? 0);

const contourTraceCount = (page: import('@playwright/test').Page) =>
  page.evaluate(
    () =>
      ((document.querySelector('.js-plotly-plot') as any)?.data ?? []).filter(
        (trace: any) => trace.type === 'contour',
      ).length,
  );

const contourLevelCount = (page: import('@playwright/test').Page) =>
  page.evaluate(() => {
    const trace = ((document.querySelector('.js-plotly-plot') as any)?.data ?? []).find(
      (item: any) => item.type === 'contour',
    );
    return trace?.contours?.value?.length ?? 0;
  });

test('map demo switches equidistant and non-equidistant contour paths', async ({ page }) => {
  await page.goto('/spike/map-demo');
  await expect(page.getByRole('heading', { name: 'MapPlot 渲染验证' })).toBeVisible();
  await expect.poll(() => plotTraceCount(page)).toBe(1);
  await expect.poll(() => contourLevelCount(page)).toBe(10);
  await expect(page.locator('.colorbar')).toHaveCount(1);

  await page.getByRole('button', { name: '切换到非等距' }).click();
  await expect.poll(() => contourTraceCount(page)).toBe(1);
  await expect.poll(() => plotTraceCount(page)).toBe(1);
  await expect.poll(() => contourLevelCount(page)).toBe(6);
  await expect(page.locator('.colorbar')).toHaveCount(1);
  await expect(page.locator('.js-plotly-plot')).toBeVisible();
  await expect(page).toHaveScreenshot('e2e-map-nonequidistant.png', {
    maxDiffPixelRatio: 0.02,
  });
});

test('surface demo renders surface and bargraph traces', async ({ page }) => {
  await page.goto('/spike/surface-demo');
  const firstType = () =>
    page.evaluate(() => (document.querySelector('.js-plotly-plot') as any)?.data?.[0]?.type);
  await expect.poll(firstType).toBe('surface');

  await page.getByRole('button', { name: 'Bargraph' }).click();
  await expect.poll(firstType).toBe('bar3d');
  await expect.poll(() => page.evaluate(() => (document.querySelector('.js-plotly-plot') as any)?.data?.[0]?.z?.length ?? 0)).toBe(30);
  await expect(page).toHaveScreenshot('e2e-surface-bargraph.png', {
    maxDiffPixelRatio: 0.02,
  });
});

test('section demo keeps constant and 200 point curve traces', async ({ page }) => {
  await page.goto('/spike/section-demo');
  await expect(page.locator('.js-plotly-plot')).toHaveCount(2);
  const counts = await page.evaluate(() =>
    [...document.querySelectorAll('.js-plotly-plot')].map((plot: any) =>
      plot.data.map((trace: any) => trace.x.length),
    ),
  );
  expect(counts[0]).toEqual([30, 30, 30]);
  expect(counts[1]).toEqual([200]);
  await expect(page).toHaveScreenshot('e2e-section-curve.png', {
    maxDiffPixelRatio: 0.02,
  });
});

test('main toolbar opens project dialog', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('button', { name: '工程' })).toBeVisible();
  await expect(page.getByRole('button', { name: '导出' })).toBeVisible();
  await page.getByRole('button', { name: '工程' }).click();
  await expect(page.getByRole('heading', { name: '工程文件' })).toBeVisible();
  await expect(page.getByRole('button', { name: '保存工程' })).toBeVisible();
  await expect(page).toHaveScreenshot('e2e-project-dialog.png', {
    maxDiffPixelRatio: 0.02,
  });

  await page.getByRole('button', { name: '关闭' }).click();
  await page.getByRole('button', { name: '导入数据' }).click();
  await expect(page.getByRole('heading', { name: '导入三列散点' })).toBeVisible();
  await expect(page.getByRole('button', { name: '选择文件' })).toBeVisible();
});

test('roadmap dialog previews planned capabilities', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: '功能蓝图', exact: true }).click();
  await expect(page.getByRole('heading', { name: '功能蓝图' })).toBeVisible();
  await expect(page.getByText('下一阶段重点')).toBeVisible();
  await expect(page.getByText('Benchmark · UniPlot Feature Map')).toBeVisible();
  await expect(page.getByRole('heading', { name: '数据工作台', exact: true })).toBeVisible();
  await expect(page.getByRole('heading', { name: '页面与标注' })).toBeVisible();
  await expect(page).toHaveScreenshot('e2e-roadmap.png', {
    maxDiffPixelRatio: 0.02,
  });
  await page.getByRole('button', { name: '关闭功能蓝图' }).click();
  await expect(page.getByRole('heading', { name: '功能蓝图' })).toHaveCount(0);
});
