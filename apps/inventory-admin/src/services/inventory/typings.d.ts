// Inventory Admin API Types

declare namespace InventoryAPI {
  // Pagination
  interface PaginationInfo {
    page: number;
    per_page: number;
    total_items: number;
    total_pages: number;
  }

  // Inventory List
  interface InventoryListItem {
    sku_id: number;
    quantity: number;
    status: 'out_of_stock' | 'low_stock' | 'normal';
    created_at: string;
    last_updated_at: string;
  }

  interface InventoryListResponse {
    items: InventoryListItem[];
    pagination: PaginationInfo;
  }

  interface InventoryListParams {
    sku_id?: number;
    status?: 'all' | 'out_of_stock' | 'low_stock' | 'normal';
    sort?: 'sku_asc' | 'quantity_asc' | 'updated_desc';
    page?: number;
    per_page?: number;
  }

  // Inventory Detail
  interface InventoryDetail {
    sku_id: number;
    quantity: number;
    status: string;
    created_at: string;
    last_updated_at: string;
  }

  // Adjustment
  interface AdjustmentRequest {
    adjustment_type: 'increase' | 'decrease';
    quantity: number;
    reason: string;
    last_updated_at: string;
  }

  interface AdjustmentResponse {
    operation_id: string;
    sku_id: number;
    adjustment_type: string;
    quantity: number;
    before_quantity: number;
    after_quantity: number;
    reason: string;
    adjusted_at: string;
  }

  // History
  interface HistoryEntry {
    id: number;
    operation_id: string;
    target_operation_id?: string;
    operation_type: string;
    change_amount: number;
    before_quantity: number;
    after_quantity: number;
    reason?: string;
    created_at: string;
  }

  interface HistoryListResponse {
    entries: HistoryEntry[];
    pagination: PaginationInfo;
  }

  interface HistoryListParams {
    page?: number;
    per_page?: number;
  }

  // Error Response
  interface ErrorResponse {
    code: string;
    message: string;
    details?: Record<string, unknown>;
  }

  // Ledger (変動履歴)
  interface LedgerEntry {
    id: number;
    operation_id: string;
    target_operation_id?: string;
    sku_id: number;
    operation_type: 'DECREASE' | 'COMPENSATE' | 'ADJUSTMENT' | 'INITIAL_LOAD';
    change_amount: number;
    before_quantity: number;
    after_quantity: number;
    reason?: string;
    created_at: string;
  }

  interface LedgerListResponse {
    entries: LedgerEntry[];
    pagination: PaginationInfo;
  }

  interface LedgerListParams {
    sku_id?: number;
    operation_type?: string;
    start_date?: string;
    end_date?: string;
    operation_id?: string;
    page?: number;
    per_page?: number;
  }

  // Dashboard Summary
  interface DashboardSummary {
    total_skus: number;
    out_of_stock_count: number;
    low_stock_count: number;
    low_stock_threshold: number;
  }

  // Dashboard Alerts
  interface AlertItem {
    sku_id: number;
    quantity: number;
    last_updated_at: string;
  }

  interface DashboardAlerts {
    out_of_stock: AlertItem[];
    low_stock: AlertItem[];
    error_count: number;
  }

  // Dashboard Chart
  interface ChartDataPoint {
    hour: string;
    decrease_count: number;
    compensate_count: number;
  }

  interface DashboardChartData {
    data: ChartDataPoint[];
  }

  // Idempotency Records (冪等性レコード)
  interface IdempotencyRecord {
    operation_id: string;
    operation_type: 'DECREASE' | 'COMPENSATE' | 'INQUIRE';
    sku_id: number;
    quantity: number;
    status: 'APPLIED' | 'SKIPPED' | 'FAILED';
    seen_count: number;
    created_at: string;
    last_seen_at: string;
    error_message?: string;
  }

  interface IdempotencyListResponse {
    records: IdempotencyRecord[];
    pagination: PaginationInfo;
  }

  interface IdempotencyListParams {
    operation_id?: string;
    prefix?: boolean;
    status?: string;
    type?: string;
    page?: number;
    per_page?: number;
  }

  // Import (データインポート)
  type ImportType = 'new_only' | 'overwrite' | 'adjust';

  interface ImportPreviewRow {
    row_number: number;
    sku_id: number;
    quantity: number;
    current_quantity: number | null;
    action: string;
    error: string | null;
  }

  interface ImportStats {
    total: number;
    valid: number;
    errors: number;
    skipped: number;
  }

  interface ImportPreviewResponse {
    rows: ImportPreviewRow[];
    stats: ImportStats;
  }

  interface ImportRow {
    sku_id: number;
    quantity: number;
  }

  interface ImportExecuteRequest {
    import_type: ImportType;
    rows: ImportRow[];
  }

  interface ImportExecuteError {
    row_number: number;
    sku_id: number;
    message: string;
  }

  interface ImportExecuteResponse {
    processed: number;
    failed: number;
    errors: ImportExecuteError[];
  }

  // System Settings
  interface SettingsResponse {
    low_stock_threshold: number;
    idempotency_ttl_days: number;
  }

  interface UpdateSettingsRequest {
    low_stock_threshold?: number;
    idempotency_ttl_days?: number;
  }
}
