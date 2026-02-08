// Inventory Admin API Services
import { request } from '@umijs/max';

const BASE_URL = '/api/admin/inventory';
const LEDGER_URL = '/api/admin/ledger';

/**
 * Get inventory list
 */
export async function getInventoryList(
  params: InventoryAPI.InventoryListParams,
): Promise<InventoryAPI.InventoryListResponse> {
  return request<InventoryAPI.InventoryListResponse>(BASE_URL, {
    method: 'GET',
    params,
  });
}

/**
 * Get inventory detail by SKU ID
 */
export async function getInventoryDetail(
  skuId: number,
): Promise<InventoryAPI.InventoryDetail> {
  return request<InventoryAPI.InventoryDetail>(`${BASE_URL}/${skuId}`, {
    method: 'GET',
  });
}

/**
 * Create inventory adjustment
 */
export async function createAdjustment(
  skuId: number,
  data: InventoryAPI.AdjustmentRequest,
): Promise<InventoryAPI.AdjustmentResponse> {
  return request<InventoryAPI.AdjustmentResponse>(`${BASE_URL}/${skuId}/adjustments`, {
    method: 'POST',
    data,
  });
}

/**
 * Get inventory history by SKU ID
 */
export async function getInventoryHistory(
  skuId: number,
  params: InventoryAPI.HistoryListParams,
): Promise<InventoryAPI.HistoryListResponse> {
  return request<InventoryAPI.HistoryListResponse>(`${BASE_URL}/${skuId}/history`, {
    method: 'GET',
    params,
  });
}

/**
 * Get ledger list (変動履歴一覧)
 */
export async function getLedgerList(
  params: InventoryAPI.LedgerListParams,
): Promise<InventoryAPI.LedgerListResponse> {
  return request<InventoryAPI.LedgerListResponse>(LEDGER_URL, {
    method: 'GET',
    params,
  });
}

/**
 * Export ledger as CSV (変動履歴エクスポート)
 */
export async function exportLedgerCsv(
  params: Omit<InventoryAPI.LedgerListParams, 'page' | 'per_page'>,
): Promise<Blob> {
  return request<Blob>(`${LEDGER_URL}/export`, {
    method: 'GET',
    params,
    responseType: 'blob',
  });
}

// =============================================================================
// Dashboard APIs
// =============================================================================

const DASHBOARD_URL = '/api/admin/dashboard';

/**
 * Get dashboard summary
 */
export async function getDashboardSummary(): Promise<InventoryAPI.DashboardSummary> {
  return request<InventoryAPI.DashboardSummary>(`${DASHBOARD_URL}/summary`, {
    method: 'GET',
  });
}

/**
 * Get dashboard alerts
 */
export async function getDashboardAlerts(): Promise<InventoryAPI.DashboardAlerts> {
  return request<InventoryAPI.DashboardAlerts>(`${DASHBOARD_URL}/alerts`, {
    method: 'GET',
  });
}

/**
 * Get dashboard chart data
 */
export async function getDashboardChartData(): Promise<InventoryAPI.DashboardChartData> {
  return request<InventoryAPI.DashboardChartData>(`${DASHBOARD_URL}/chart-data`, {
    method: 'GET',
  });
}

// =============================================================================
// Idempotency Records APIs
// =============================================================================

const IDEMPOTENCY_URL = '/api/admin/idempotency-records';

/**
 * Get idempotency records list (冪等性レコード一覧)
 */
export async function getIdempotencyRecords(
  params: InventoryAPI.IdempotencyListParams,
): Promise<InventoryAPI.IdempotencyListResponse> {
  return request<InventoryAPI.IdempotencyListResponse>(IDEMPOTENCY_URL, {
    method: 'GET',
    params,
  });
}

// =============================================================================
// Import APIs (データインポート)
// =============================================================================

const IMPORT_URL = '/api/admin/import';

/**
 * Preview import (インポートプレビュー)
 */
export async function previewImport(
  file: File,
  importType: InventoryAPI.ImportType,
): Promise<InventoryAPI.ImportPreviewResponse> {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('import_type', importType);

  return request<InventoryAPI.ImportPreviewResponse>(`${IMPORT_URL}/preview`, {
    method: 'POST',
    data: formData,
  });
}

/**
 * Execute import (インポート実行)
 */
export async function executeImport(
  importType: InventoryAPI.ImportType,
  rows: InventoryAPI.ImportRow[],
): Promise<InventoryAPI.ImportExecuteResponse> {
  return request<InventoryAPI.ImportExecuteResponse>(`${IMPORT_URL}/execute`, {
    method: 'POST',
    data: {
      import_type: importType,
      rows,
    },
  });
}

// =============================================================================
// Settings APIs (システム設定)
// =============================================================================

const SETTINGS_URL = '/api/admin/settings';

/**
 * Get system settings (システム設定取得)
 */
export async function getSettings(): Promise<InventoryAPI.SettingsResponse> {
  return request<InventoryAPI.SettingsResponse>(SETTINGS_URL, {
    method: 'GET',
  });
}

/**
 * Update system settings (システム設定更新)
 */
export async function updateSettings(
  data: InventoryAPI.UpdateSettingsRequest,
): Promise<InventoryAPI.SettingsResponse> {
  return request<InventoryAPI.SettingsResponse>(SETTINGS_URL, {
    method: 'PUT',
    data,
  });
}
