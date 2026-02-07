// Inventory Admin API Services
import { request } from '@umijs/max';

const BASE_URL = '/api/admin/inventory';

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
