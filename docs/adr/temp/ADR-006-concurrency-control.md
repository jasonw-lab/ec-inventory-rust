# ADR-006 並行制御と整合性

## メタデータ
- **ステータス:** 提案中
- **日付:** 2026-02-05
- **決定者:** アーキテクチャチーム
- **依存:** ADR-001 (悲観ロック採用), ADR-003 (Data Model)

## コンテキスト
在庫管理において「売り越し（negative inventory）」は絶対に許容できない。
同一SKUへの並行アクセス（複数注文の同時確定）においても、確実に競合を検出・制御し、整合性を保つ必要がある。

ADR-001で悲観ロック（`SELECT ... FOR UPDATE`）を採用することは既に決定しているが、具体的な実装方式とホットSKU対策を本ADRで定義する。

## 決定事項

### 1. トランザクション分離レベル
- **採用:** `REPEATABLE READ` (MySQL InnoDB デフォルト)
- **理由:**
  - 同一トランザクション内での読み取り一貫性が保証される
  - `SELECT ... FOR UPDATE` と組み合わせて確実なロックが可能
  - ファントムリード防止（Gap Lock）

### 2. 悲観ロック実装パターン

#### 基本フロー
```rust
async fn decrease_inventory(
    db: &DatabaseConnection,
    sku_id: SkuId,
    quantity: Quantity,
) -> Result<Stock, ServiceError> {
    // トランザクション開始
    let txn = db.begin().await?;
    
    // 1. 排他ロック取得 + 在庫取得
    let stock = entity::inventory_items::Entity::find()
        .filter(entity::inventory_items::Column::SkuId.eq(sku_id.0))
        .lock_exclusive()  // SELECT ... FOR UPDATE
        .one(&txn)
        .await?
        .ok_or(ServiceError::SkuNotFound)?;
    
    // 2. 在庫不足チェック
    if stock.quantity < quantity.0 {
        txn.rollback().await?;
        return Err(ServiceError::InsufficientStock {
            requested: quantity.0,
            available: stock.quantity,
        });
    }
    
    // 3. 在庫減算
    let new_quantity = stock.quantity - quantity.0;
    
    entity::inventory_items::ActiveModel {
        sku_id: Set(sku_id.0),
        quantity: Set(new_quantity),
        last_updated_at: Set(Utc::now().naive_utc()),
        ..Default::default()
    }
    .update(&txn)
    .await?;
    
    // 4. 監査ログ記録
    // ...
    
    // 5. コミット
    txn.commit().await?;
    
    Ok(Stock { sku_id, quantity: new_quantity })
}
```

### 3. デッドロック対策
MySQLのInnoDBでは、複数行を同時にロックする場合、ロック取得順序が異なるとデッドロックが発生する可能性がある。

#### 対策1: 単一SKU操作に限定
- Phase 1では複数SKUの一括減算APIを提供しない（ADR-004で決定済み）
- 単一SKUのみをロックするため、デッドロックリスクは極小

#### 対策2: リトライ機構
デッドロックが発生した場合（エラーコード 1213）、自動リトライを行う。

```rust
const MAX_RETRIES: u32 = 3;

for attempt in 0..MAX_RETRIES {
    match decrease_inventory(db, sku_id, quantity).await {
        Err(ServiceError::Deadlock) if attempt < MAX_RETRIES - 1 => {
            tokio::time::sleep(Duration::from_millis(50 * 2_u64.pow(attempt))).await;
            continue;
        }
        result => return result,
    }
}
```

### 4. ホットSKU対策（最適化オプション）
特定の人気商品（ホットSKU）への集中アクセスにより、行ロックの競合が激化する場合の対策。

#### Phase 1: 悲観ロックのみ（標準実装）
- 要件（500 RPS）に対して、通常のSKU分散であれば十分な性能を達成可能
- 負荷試験で問題が確認されるまでは最適化を行わない

#### Phase 2: 原子UPDATE（条件付き採用）
負荷試験で特定SKUのロック競合がボトルネックと判明した場合のみ、以下を検討する：

```sql
-- ロック取得せずに在庫を減算（原子性保証）
UPDATE inventory_items
SET quantity = quantity - ?
WHERE sku_id = ?
  AND quantity >= ?;  -- 在庫不足時はAffected Rows = 0
```

**メリット:** ロック待ち時間なし
**デメリット:** 
- 在庫数を事前に取得できない（before_quantityの記録が困難）
- 複雑なビジネスロジック（補償の検証等）との組み合わせが難しい

**採用条件:**
- 特定SKUで P99 レイテンシ > 200ms が観測された場合
- ホットSKUのみを特別扱いする実装分岐を許容する場合

### 5. 売り越しゼロの保証
以下の多層防御で売り越しを防ぐ：

1. **アプリケーションレベル:** 減算前の在庫不足チェック
2. **DBトランザクション:** 悲観ロック（`SELECT ... FOR UPDATE`）
3. **DB制約:** `CHECK (quantity >= 0)` 制約（推奨、ADR-003で追加）

### 6. タイムアウト設定
長時間のロック保持を防ぐため、適切なタイムアウトを設定する。

```rust
// SeaORM 接続プール設定
let db = Database::connect(ConnectOptions::new(database_url)
    .max_connections(100)
    .acquire_timeout(Duration::from_secs(5))  // 接続取得タイムアウト
    .sqlx_logging(true)
).await?;

// トランザクションタイムアウト
// MySQL: SET SESSION innodb_lock_wait_timeout = 10;
```

## 代替案の検討

### 代替案1: 楽観ロック（バージョンカラム）
```sql
UPDATE inventory_items
SET quantity = ?, version = version + 1
WHERE sku_id = ? AND version = ?;
```

**却下理由:**
- 高負荷時にリトライが頻発し、レイテンシが悪化する
- 要件で「売り越しゼロ」が絶対条件であり、確実性を優先

### 代替案2: Redis分散ロック
**却下理由:**
- DBとRedisの2フェーズコミットが必要になり複雑化
- ADR-001でDB中心の設計を採用済み

## 影響
- **ポジティブ:** 
  - 売り越しの根絶（整合性の絶対保証）
  - シンプルな実装（悲観ロックのみ）
- **ネガティブ:** 
  - ホットSKUで競合が発生した場合、レイテンシが増加する可能性
  - 負荷試験で問題が出た場合、最適化（原子UPDATE）の実装が必要

## 検証方法
ADR-012（テスト戦略）で詳細化するが、以下の試験が必須：

1. **競合試験:** 同一SKUへ200並行リクエストを送り、全て成功すること
2. **整合性試験:** 減算の合計が初期在庫を超えないこと
3. **性能試験:** P99 < 200ms を達成すること
