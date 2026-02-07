# ADR-007 監査ログと補償管理

## メタデータ
- **ステータス:** 提案中
- **日付:** 2026-02-05
- **決定者:** アーキテクチャチーム
- **依存:** ADR-003 (Data Model), ADR-005 (Idempotency)

## コンテキスト
在庫変動の追跡可能性（トレーサビリティ）は、ビジネス上の監査やデバッグにおいて必須である。
要件6.3では「操作日時、種別、operation_id、sku_id、quantity、処理結果、before/after数量」の記録が求められている。

本ADRでは、監査ログ（Ledger）の設計と、補償操作の厳密性を定義する。

## 決定事項

### 1. 監査ログテーブル設計（ADR-003 Q6対応）

#### テーブル: `inventory_ledger`
| カラム名 | 型 | 制約 | 説明 |
|---|---|---|---|
| `id` | BIGINT | PK, AUTO_INCREMENT | ログID |
| `operation_id` | VARCHAR(128) | NOT NULL, INDEX | 関連操作ID |
| `sku_id` | BIGINT UNSIGNED | NOT NULL, INDEX | 対象SKU |
| `operation_type` | ENUM('DECREASE', 'COMPENSATE', 'INITIAL_LOAD', 'ADJUSTMENT') | NOT NULL | 操作種別 |
| `change_amount` | INT | NOT NULL | 変動量（減算は負、補償は正） |
| `before_quantity` | INT | NOT NULL | 変更前の在庫数 |
| `after_quantity` | INT | NOT NULL | 変更後の在庫数 |
| `target_operation_id` | VARCHAR(128) | NULL | 補償対象ID（補償時のみ） |
| `created_at` | DATETIME | NOT NULL, INDEX | 記録日時 |

**INDEX設計:**
- PRIMARY KEY: `(id)`
- INDEX: `(operation_id)` - 操作IDでの検索
- INDEX: `(sku_id, created_at DESC)` - SKU別変動履歴の時系列参照
- INDEX: `(created_at)` - 保持期間管理

### 2. 記録タイミング
監査ログはトランザクションコミット直前に記録する（冪等性レコードと同一トランザクション内）。

```rust
async fn decrease_with_audit(
    txn: &DatabaseTransaction,
    sku_id: SkuId,
    quantity: Quantity,
    operation_id: OperationId,
) -> Result<(), ServiceError> {
    // 1. 在庫ロック・取得
    let stock = inventory_repo.find_for_update(txn, sku_id).await?;
    let before_qty = stock.quantity;
    
    // 2. 在庫減算
    let after_qty = before_qty - quantity.0;
    inventory_repo.update_quantity(txn, sku_id, after_qty).await?;
    
    // 3. 監査ログ記録
    ledger_repo.record(txn, LedgerEntry {
        operation_id: operation_id.clone(),
        sku_id,
        operation_type: OperationType::Decrease,
        change_amount: -(quantity.0),
        before_quantity: before_qty,
        after_quantity: after_qty,
        target_operation_id: None,
    }).await?;
    
    // 4. 冪等性レコード保存
    idempotency_repo.save(txn, ...).await?;
    
    Ok(())
}
```

### 3. 補償の厳密性（二重補償・過剰補償の防止）

#### 過剰補償防止（ADR-004 Q7対応）
補償時に、対象減算の数量を超える補償を拒否する。

```rust
async fn validate_compensation(
    target_operation_id: &OperationId,
    quantity: Quantity,
) -> Result<(), ServiceError> {
    // 対象減算の情報を取得
    let target = idempotency_repo
        .find_by_operation_id(target_operation_id)
        .await?
        .ok_or(ServiceError::TargetOperationNotFound)?;
    
    // 数量検証
    if quantity.0 > target.quantity {
        return Err(ServiceError::ExcessiveCompensation {
            requested: quantity.0,
            original: target.quantity,
        });
    }
    
    Ok(())
}
```

#### 二重補償防止
同一 `operation_id` での補償リクエストは、冪等性制御により自動的に重複排除される（ADR-005参照）。

### 4. 保持期間とクリーンアップ

#### 監査ログの保持期間
- **Phase 1:** 90日間（デモ用途として十分）
- **本番:** ビジネス要件に応じて延長（例: 1年、2年）

#### クリーンアップ戦略
定期バッチで古いログを削除する。

```sql
-- 90日より古いログを削除
DELETE FROM inventory_ledger
WHERE created_at < DATE_SUB(NOW(), INTERVAL 90 DAY)
LIMIT 10000;  -- 段階的削除
```

**代替案:** パーティショニング（大規模運用時）
```sql
-- 月次パーティション
ALTER TABLE inventory_ledger
PARTITION BY RANGE (TO_DAYS(created_at)) (
    PARTITION p202602 VALUES LESS THAN (TO_DAYS('2026-03-01')),
    PARTITION p202603 VALUES LESS THAN (TO_DAYS('2026-04-01')),
    ...
);

-- 古いパーティションを削除（瞬時）
ALTER TABLE inventory_ledger DROP PARTITION p202602;
```

### 5. 初期在庫投入の記録

初期データ投入時も監査ログに記録する。

```sql
-- 初期在庫投入例
INSERT INTO inventory_items (sku_id, quantity, last_updated_at)
VALUES (1001, 100, NOW());

INSERT INTO inventory_ledger (
    operation_id, sku_id, operation_type,
    change_amount, before_quantity, after_quantity, created_at
) VALUES (
    'INIT-2026-02-05-1001',  -- 初期データ用のoperation_id
    1001,
    'INITIAL_LOAD',
    100,
    0,
    100,
    NOW()
);
```

### 6. 機密情報の扱い
監査ログには以下を記録**しない**：
- ユーザーの個人情報（氏名、メールアドレス等）
- 決済情報

記録するのは在庫変動の**事実**のみ（sku_id, quantity, operation_id）。

## 代替案の検討

### 代替案1: イベントソーシング（Event Sourcing）
全ての状態変化をイベントとして記録し、現在の在庫を再構築する方式。

**却下理由:**
- 実装が複雑であり、Phase 1としてはオーバーエンジニアリング
- 在庫照会時にイベント再生が必要となり、パフォーマンス悪化のリスク

### 代替案2: 監査ログの非同期書き込み（Kafka等）
トランザクション外で監査ログを送信する方式。

**却下理由:**
- ログの欠損リスクがある（送信失敗時）
- 在庫変更とログが原子的でないため、整合性が保証されない

## 影響
- **ポジティブ:** 
  - 全ての在庫変動が追跡可能
  - 補償の厳密性確保（過剰補償・二重補償の防止）
- **ネガティブ:** 
  - 監査ログへの書き込みがトランザクションのレイテンシに影響（軽微）
  - ストレージ容量の増加（定期クリーンアップで管理）

## 次のアクション
- 初期データ投入用のSQLスクリプト作成（`docs/db/initial_data.sql`）
