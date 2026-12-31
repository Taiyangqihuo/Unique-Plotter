import { expect, test } from '@playwright/test';

test('import dialog shows readable backend error objects instead of [object Object]', async ({ page }) => {
  await page.addInitScript(() => {
    (window as any).__TAURI_INTERNALS__ = {
      invoke: async (cmd: string) => {
        switch (cmd) {
          case 'plugin:dialog|open':
            return 'broken-encoding.csv';
          case 'preview_file':
            return ['x,y,z', '1,2,3'];
          case 'import_map':
            throw { message: '文件编码无法识别：请使用 UTF-8 或 GBK / GB18030 编码的文本文件' };
          default:
            return undefined;
        }
      },
    };
  });

  await page.goto('/');
  await page.getByRole('button', { name: '导入数据' }).click();
  await page.getByRole('button', { name: '选择文件' }).click();
  await page.getByRole('button', { name: '确认导入' }).click();
  const alert = page.getByRole('alert');
  await expect(alert).toContainText('文件编码无法识别');
  await expect(alert).not.toContainText('[object Object]');
});
