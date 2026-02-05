# ADR-005 冪等性設計

## メタデータ
- **ステータス:** 提案中
- **日付:** 2026-02-05
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001, ADR-003 (Data Model), ADR-004 (API Design)

## コンテキスト
在庫管理サービスの変更系API（減算・補償）は、ネットワーク障害やクライアント側のリトライにより同一リクエストが複数回送信される可能性がある。
要件では「同一 `operation_id` の重複処理を防ぐ」「処理済みの場合は初回と同等の結果を返す」「最低7日間の冪等性保証」が定義されている。

本ADRでは、冪等性を実現するための具体的な設計を定義する。

## 決定事項

### 1. operation_id の定義と制約
- **形式:** UUID v4 (推奨), ASCII文字列 `[A-Za-z0-9-]`, 1-128文字
- **生成者:** クライアント（呼び出し元サービス）
- **スコープ:** グローバル一意（システム全体で重複しない）
- **要件参照:** `docs/design/requirements.md` 4.1節

### 2. 補償操作の識別方法（ADR-004 Q1の解決）
補償APIは以下の2つのIDを持つ：
1. **`operation_id`**: 補償操作自体の冪等性キー（新規UUID）
2. **`target_operation_id`**: 取り消し対象の減算操作のID

#### 補償APIリクエストスキーマ（確定版）
```json
{
  "operation_id": "comp-uuid-12345",       // この補償自体のID
  "target_operation_id": "dec-uuid-67890", // 取り消す減算のID
  "sku_id": 12345,
  "quantity": 1
}
```

### 3. 冪等性テーブル設計（ADR-003のQ1, Q2対応）

#### テーブル: `operation_idempotency`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `operation_id` | VARCHAR(128) | PK | 操作ID |
| `sku_id` | BIGINT UNSIGNED | NOT NULL | 対象SKU |
| `operation_type` | ENUM('DECREASE', 'COMPENSATE') | NOT NULL | 操作種別 |
| `quantity` | INT | NOT NULL | 処理数量 |
| `target_operation_id` | VARCHAR(128) | NULL | 補償対象ID（補償時のみ） |
| `status` | ENUM('APPLIED', 'FAILED') | NOT NULL | 処理結果 |
| `created_at` | DATETIME | NOT NULL, INDEX | 作成日時（TTL用） |

**制約:**
- PRIMARY KEY: `(operation_id)`
- UNIQUE INDEX: `(operation_id, sku_id)` - 同一IDで異なるSKUを防ぐ
- INDEX: `(created_at)` - TTLクリーンアップ用
- 外部キー: `target_operation_id` → `operation_idempotency(operation_id)` (補償の整合性)

### 4. 冪等性チェックフロー

#### 減算 (Decrease) の場合
```rust
// 1. 冪等性チェック
let existing = idempotency_repo.find_by_operation_id(operation_id).await?;

if let Some(record) = existing {
    // 既処理の場合
    if record.sku_id != request.sku_id || record.quantity != request.quantity {
        // パラメータ不一致 → コンフリクトエラー
        return Err(ServiceError::IdempotencyConflict);
    }
    // 処理済み → 既存結果を返す
    return Ok(DecreaseResult::AlreadyProcessed { ... });
}

// 2. トランザクション開始
let txn = db.begin().await?;

// 3. 在庫ロック・減算
let stock = inventory_repo.find_for_update(&txn, sku_id).await?;
// ... (減算処理)

// 4. 冪等性レコード保存
idempotency_repo.save(&txn, IdempotencyRecord {
    operation_id,
    sku_id,
    operation_type: OperationType::Decrease,
    quantity,
    target_operation_id: None,
    status: Status::Applied,
}).await?;

// 5. コミット
txn.commit().await?;
```

#### 補償 (Compensate) の場合
```rust
// 1. 冪等性チェック（補償自体の重複防止）
let existing = idempotency_repo.find_by_operation_id(operation_id).await?;
if existing.is_some() {
    return Ok(CompensateResult::AlreadyProcessed);
}

// 2. 対象減算の存在確認
let target = idempotency_repo.find_by_operation_id(target_operation_id).await?
    .ok_or(ServiceError::TargetOperationNotFound)?;

if target.operation_type != OperationType::Decrease {
    return Err(ServiceError::InvalidTargetOperation);
}

// 3. 数量検証（過剰補償防止）
if request.quantity > target.quantity {
    return Err(ServiceError::ExcessiveCompensation);
}

// 4. トランザクション開始・在庫増加
let txn = db.begin().await?;
// ... (補償処理)

// 5. 冪等性レコード保存（target_operation_idを記録）
idempotency_repo.save(&txn, IdempotencyRecord {
    operation_id,
    target_operation_id: Some(target_operation_id),
    ...
}).await?;

txn.commit().await?;
```

### 5. TTL とクリーンアップ
- **保持期間:** 7日間（要件）
- **クリーンアップ方法:** 
  - **推奨:** 定期バッチジョブ（cron, Kubernetes CronJob等）で `created_at < NOW() - INTERVAL 7 DAY` を削除
  - **代替案:** MySQL Event Scheduler（運用負荷低いがDB依存）

```sql
-- バッチ削除クエリ例
DELETE FROM operation_idempotency
WHERE created_at < DATE_SUB(NOW(), INTERVAL 7 DAY)
LIMIT 1000;  -- 一度に大量削除を避ける
```

### 6. 既処理時のレスポンス（ADR-004 Q2, Q4対応）
処理済みの場合、レスポンスボディをDBに保存せず、以下の情報を返す：

```json
{
  "operation_id": "uuid-string",
  "sku_id": 12345,
  "result": "ALREADY_PROCESSED",
  "quantity_after": 99,  // 現在の在庫数（再計算）
  "processed_at": "2026-02-05T10:00:00Z"  // 初回処理時刻
}
```

## 代替案の検討

### 代替案1: Redisベースの冪等性管理
- **メリット:** 高速、TTL自動削除
- **デメリット:** 
  - DBトランザクションと分離されるため、Atomicityが保証されない
  - Redis障害時に冪等性保証が失われる
- **判断:** ADR-001で「データベース・ロギング」を採用済みのため不採用

### 代替案2: レスポンスボディのキャッシュ
- **メリット:** 完全に同一のレスポンスを返せる
- **デメリット:** DB容量増加、在庫数が変化した場合に古い値になる
- **判断:** Phase 1では `result: "ALREADY_PROCESSED"` + 現在値の返却で十分

## 影響
- **ポジティブ:** 
  - 補償操作の整合性が明確化（過剰補償・二重補償の防止）
  - DBトランザクションと同一のAtomicityを持つ
- **ネガティブ:** 
  - 冪等性テーブルへの書き込みがレイテンシに影響する（軽微）

## 次のアクション
- ADR-004（API設計）の補償API仕様を本ADRに基づき更新
- ADR-003（データモデル）の冪等性テーブル定義を本ADRに基づき更新
