/** 统一提取 Tauri / JS 错误的可读文本，避免对象被显示成 [object Object]。 */
export function errorMessage(error: unknown, fallback = '操作失败'): string {
  if (error instanceof Error && error.message.trim()) return error.message;
  if (typeof error === 'string' && error.trim()) return error;
  if (error && typeof error === 'object') {
    const record = error as Record<string, unknown>;
    for (const key of ['message', 'error', 'reason']) {
      const value = record[key];
      if (typeof value === 'string' && value.trim()) return value;
    }
    try {
      const text = JSON.stringify(error);
      if (text && text !== '{}') return text;
    } catch {
      // 忽略无法序列化的错误对象
    }
  }
  if (error === null || error === undefined) return fallback;
  const text = String(error);
  return text && text !== '[object Object]' ? text : fallback;
}
