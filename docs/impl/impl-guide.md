# Rust 商用プロジェクト Lint 設定ガイド

> 更新日: 2026-02-08
> 対象: Rust stable 1.74+

---

## 1. clippy.toml

```toml
# =============================================================================
# Clippy Configuration for Production Rust Projects
# =============================================================================

# -----------------------------------------------------------------------------
# Complexity Limits
# -----------------------------------------------------------------------------

# 関数の認知的複雑度の上限（デフォルト: 25）
# 商用コードでは保守性を重視し、やや厳しめに設定
cognitive-complexity-threshold = 20

# 関数の行数上限（デフォルト: 100）
# 長すぎる関数は分割を促す
too-many-lines-threshold = 80

# 関数の引数数上限（デフォルト: 7）
# 引数が多い場合は構造体にまとめることを推奨
too-many-arguments-threshold = 6

# 型の定義が長すぎる場合の警告（デフォルト: 250）
type-complexity-threshold = 200

# -----------------------------------------------------------------------------
# Naming Conventions
# -----------------------------------------------------------------------------

# 単一文字変数名を許可するケース
# ループカウンタ、クロージャ引数など
single-char-binding-names-threshold = 4

# -----------------------------------------------------------------------------
# Disallowed Methods (panic-prone)
# -----------------------------------------------------------------------------
# 本番コードで禁止すべきメソッド
# unwrap/expect は Result/Option の安全な処理を強制

disallowed-methods = [
    # Option::unwrap - None で panic
    { path = "core::option::Option::unwrap", reason = "Use `ok_or` + `?` or `unwrap_or_default` instead" },

    # Option::expect - None で panic（メッセージ付き）
    { path = "core::option::Option::expect", reason = "Use `ok_or_else` + `?` for proper error handling" },

    # Result::unwrap - Err で panic
    { path = "core::result::Result::unwrap", reason = "Use `?` operator or `unwrap_or_else` instead" },

    # Result::expect - Err で panic（メッセージ付き）
    { path = "core::result::Result::expect", reason = "Use `?` operator with context for proper error handling" },

    # std::process::exit - 突然のプロセス終了
    { path = "std::process::exit", reason = "Return Result from main or use graceful shutdown" },

    # panic! マクロ（直接呼び出し）
    # Note: panic! は clippy では disallowed-macros で制御
]

# -----------------------------------------------------------------------------
# Disallowed Macros
# -----------------------------------------------------------------------------

disallowed-macros = [
    # panic! - 本番コードでは禁止
    { path = "std::panic", reason = "Use Result/Option for error handling, not panic" },

    # todo! - 本番コードに残すべきではない
    { path = "std::todo", reason = "Remove before production deployment" },

    # unimplemented! - 本番コードに残すべきではない
    { path = "std::unimplemented", reason = "Remove before production deployment" },

    # unreachable! - 論理的に到達不能な場合のみ許可（レビュー必須）
    # { path = "std::unreachable", reason = "Ensure this is truly unreachable" },

    # dbg! - デバッグ用、本番コードに残すべきではない
    { path = "std::dbg", reason = "Remove debug macros before production" },

    # print!/println! - 本番ではログライブラリを使用
    { path = "std::print", reason = "Use tracing/log crate instead" },
    { path = "std::println", reason = "Use tracing/log crate instead" },
    { path = "std::eprint", reason = "Use tracing/log crate instead" },
    { path = "std::eprintln", reason = "Use tracing/log crate instead" },
]

# -----------------------------------------------------------------------------
# Disallowed Types
# -----------------------------------------------------------------------------

disallowed-types = [
    # std::sync::Mutex - async コードでは tokio::sync::Mutex を使用
    # プロジェクトの方針に応じて有効化
    # { path = "std::sync::Mutex", reason = "Use tokio::sync::Mutex for async code" },
]

# -----------------------------------------------------------------------------
# Documentation Requirements
# -----------------------------------------------------------------------------

# pub 関数のドキュメントを必須にする場合
missing-docs-in-crate-items = true

# -----------------------------------------------------------------------------
# MSRV (Minimum Supported Rust Version)
# -----------------------------------------------------------------------------

msrv = "1.74"
```

---

## 2. Cargo.toml [lints] セクション

```toml
# =============================================================================
# Lint Configuration
# =============================================================================

[lints.rust]
# ---------------------------------------------------------------------------
# deny: コンパイルエラーとして扱う（事故防止に直結）
# ---------------------------------------------------------------------------

# unsafe コードを禁止（必要な場合は #[allow(unsafe_code)] で明示的に許可）
unsafe_code = "deny"

# 未使用の Result を禁止（エラーの握り潰し防止）
unused_must_use = "deny"

# 到達不能コードを禁止
unreachable_code = "deny"

# 未使用の変数（プレフィックス _ 以外）
unused_variables = "warn"

# 未使用の import
unused_imports = "warn"

# デッドコード
dead_code = "warn"

# ---------------------------------------------------------------------------
# warn: 警告として扱う（CI では --deny warnings で deny 扱いにできる）
# ---------------------------------------------------------------------------

# ドキュメントの欠落
missing_docs = "warn"

# 不適切なドキュメントリンク
rustdoc_invalid_codeblock_attributes = "warn"


[lints.clippy]
# ---------------------------------------------------------------------------
# deny: 絶対に許可しない（事故に直結）
# ---------------------------------------------------------------------------

# await しない Future（非同期処理の実行漏れ）
unused_async = "deny"

# as による安全でない型キャスト
cast_possible_truncation = "deny"
cast_sign_loss = "deny"
cast_possible_wrap = "deny"

# 整数演算のオーバーフロー可能性
arithmetic_side_effects = "deny"

# ---------------------------------------------------------------------------
# warn: 警告（改善推奨だが緊急性は低い）
# ---------------------------------------------------------------------------

# 全般的なペダンティックルール（厳格だが有用）
pedantic = { level = "warn", priority = -1 }

# 以下は pedantic に含まれるが、特に重要なので明示
missing_errors_doc = "warn"
missing_panics_doc = "warn"
doc_markdown = "warn"

# パフォーマンス関連
perf = { level = "warn", priority = -1 }

# 疑わしいコード
suspicious = { level = "warn", priority = -1 }

# 複雑すぎる式
cognitive_complexity = "warn"
too_many_lines = "warn"
too_many_arguments = "warn"

# Clone の不要な呼び出し
redundant_clone = "warn"

# 不要な collect
needless_collect = "warn"

# ---------------------------------------------------------------------------
# allow: 明示的に許可（チームで合意済み）
# ---------------------------------------------------------------------------

# モジュール名と同名の型は許可（lib.rs で再エクスポートするパターン）
module_name_repetitions = "allow"

# 構造体の命名で接尾辞 Error を許可
module_inception = "allow"

# Result を返す関数に Err ケースがない場合（infallible 関数）
# 将来の拡張性のために許可
unnecessary_wraps = "allow"

# bool を返す関数の is_ プレフィックス強制を緩和
wrong_self_convention = "allow"

# 単一実装の trait（テスト用モックなど）
single_match_else = "allow"

# if let Some(x) = ... の代わりに matches! を使う提案を緩和
match_bool = "allow"
```

---

## 3. なぜこの設定が商用向けなのか

### deny レベルの理由

| 設定 | 理由 |
|------|------|
| `unsafe_code` | メモリ安全性を Rust に任せる。unsafe が必要な場合は明示的に許可し、レビュー必須とする |
| `unused_must_use` | `Result` や `Future` を無視すると、エラーや非同期処理が握り潰される |
| `unused_async` | `await` 忘れは非同期処理が実行されない深刻なバグ |
| `cast_*` | 数値型キャストによる値の切り捨て・符号反転は決済・在庫システムで致命的 |
| `arithmetic_side_effects` | 整数オーバーフローは金額・数量計算で事故に直結 |

### disallowed-methods の理由

| 禁止メソッド | 理由 |
|-------------|------|
| `unwrap()` / `expect()` | 本番で panic すると503/500エラー。`?` 演算子で適切なエラー伝播を強制 |
| `std::process::exit` | グレースフルシャットダウンを妨げ、リソースリークの原因 |

### disallowed-macros の理由

| 禁止マクロ | 理由 |
|-----------|------|
| `panic!` | 本番で panic は許容しない。`Result` で処理 |
| `todo!` / `unimplemented!` | 本番に残ると panic。CI で検出して防ぐ |
| `dbg!` | 本番に残るとログが汚染される |
| `print!` / `println!` | 構造化ログ（tracing）を使用すべき |

### 複雑度制限の理由

| 設定 | 値 | 理由 |
|------|-----|------|
| 認知的複雑度 | 20 | 新人でも理解できるコードを維持 |
| 関数行数 | 80 | 1画面に収まるサイズで可読性確保 |
| 引数数 | 6 | 多すぎる引数は設計見直しのサイン |

---

## 4. テストコード向け `#[allow(...)]` 運用指針

### 基本方針

テストコードでは本番ほど厳格である必要はない。ただし、**allow は最小限のスコープで適用**する。

### 許可すべきケース

```rust
// ファイル単位で許可（テストモジュール全体）
#![cfg_attr(test, allow(clippy::unwrap_used))]

// 関数単位で許可（個別のテスト関数）
#[test]
#[allow(clippy::unwrap_used)]
fn test_something() {
    let result = some_function().unwrap(); // テストでは unwrap OK
    assert_eq!(result, expected);
}

// ブロック単位で許可（最小スコープ推奨）
#[test]
fn test_complex_scenario() {
    #[allow(clippy::unwrap_used)]
    let setup_data = setup().unwrap();

    // 以降は通常のエラーハンドリング
    let result = function_under_test(&setup_data)?;
}
```

### テストで許可する lint 一覧

```rust
// tests/common.rs または各テストファイルの先頭
#![cfg(test)]
#![allow(
    clippy::unwrap_used,           // テストでは unwrap OK
    clippy::expect_used,           // テストでは expect OK
    clippy::panic,                 // テストでは panic OK
    clippy::indexing_slicing,      // テストではインデックスアクセス OK
    clippy::missing_panics_doc,    // テスト関数にドキュメント不要
    clippy::missing_errors_doc,    // テスト関数にドキュメント不要
    clippy::too_many_lines,        // テストは長くなりがち
)]
```

### 禁止事項（テストでも許可しない）

```rust
// これらはテストでも禁止
// - unsafe_code        : テストでも unsafe は避ける
// - unused_must_use    : テストでも Result は適切に処理
// - arithmetic_side_effects : テストデータでもオーバーフローは NG
```

### CI での運用

```yaml
# .github/workflows/ci.yml
- name: Clippy (production code)
  run: cargo clippy --all-targets --all-features -- -D warnings

- name: Clippy (allow test lints)
  run: cargo clippy --tests -- -A clippy::unwrap_used -A clippy::expect_used
```

---

## 5. 導入手順

### Step 1: clippy.toml をプロジェクトルートに配置

```bash
cp docs/impl/clippy.toml ./clippy.toml
```

### Step 2: Cargo.toml に [lints] セクションを追加

```bash
# Cargo.toml の末尾に追記
cat docs/impl/cargo-lints.toml >> Cargo.toml
```

### Step 3: 既存コードの修正

```bash
# 警告をリストアップ
cargo clippy --all-targets --all-features 2>&1 | tee clippy-report.txt

# 自動修正可能なものを適用
cargo clippy --fix --allow-dirty
```

### Step 4: CI に組み込み

```yaml
# clippy を deny warnings で実行
- run: cargo clippy --all-targets --all-features -- -D warnings
```

---

## 6. 段階的導入の推奨

一度にすべてを deny にすると既存コードが大量にエラーになる。以下の順序で導入を推奨：

| Phase | 期間 | 設定 |
|-------|------|------|
| 1 | 1週間 | 全て `warn` で開始、現状把握 |
| 2 | 2週間 | `unsafe_code`, `unused_must_use` を `deny` |
| 3 | 2週間 | `cast_*`, `arithmetic_side_effects` を `deny` |
| 4 | 継続 | 新規コードは全 lint 適用、既存は段階的修正 |

---

## 参考リンク

- [Clippy Lints 一覧](https://rust-lang.github.io/rust-clippy/master/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Cargo [lints] ドキュメント](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)
