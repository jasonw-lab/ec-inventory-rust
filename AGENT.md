# AGENT.md

## 参照ドキュメント

### 要件定義
- `docs/design/requirements.md`


### 設計書
- `docs/design

### ADR (Architecture Decision Records)
- `docs/adr/` - 技術選定の意思決定記録

### 実装プラン
- `docs/plan/plan.md` - 実装フェーズとステップの定義
- `docs/plan/ai-implement.md` - AI実装ガイド

### 実装ガイド
- `docs/impl/impl-guide.md` - Rust Lint設定ガイド（Clippy/Cargo.toml）

### 実装状況
- `docs/implementation/` - 実装済み機能のサマリ
- `docs/issues/` - Issue管理（個別のIssueファイル）


## プロジェクト固有のルール

### 自動実行ルール
- **確認を求めない** - 作業中に確認を求めず自律的に判断して進める
- **常に自動で進める** - 明示的に停止を指示されない限り作業を継続する
- **ユーザー同意を前提とする** - 明示的な拒否がない限りユーザーの同意があるものとして扱う

#### 許可確認不要のコマンド

```bash
# Rust ビルド・実行・テスト
cargo build
cargo run
cargo check
cargo test
cargo clippy
cargo fmt

# Git 操作
git status
git diff
git log
git add
git commit
git push
git pull
git fetch
git checkout
git switch
git merge
git rebase
git stash

# GitHub CLI
gh pr create
gh pr view
gh pr list
gh issue create
gh issue view
gh issue list
```

#### 確認が必要なコマンド

```bash
# ブランチ削除（確認必須）
git branch -d <branch>
git branch -D <branch>
git push origin --delete <branch>
```

### アプリケーション基盤の保護
### tempフォルダ配下のドキュメントは無視してよい（一次保存後で削除予定） 


### Issue採番ルール


### Issueファイル一覧



### ソースフォルダ構成
**重要**: 各UIベースのソースフォルダ構成は、各UIベース独自の構成に従います。
統一されたpath規約は定めません。各UIベースのベストプラクティスを尊重します。

| プロジェクト | パス | 説明 |
|-------------|------|------|
| Backend API | `apps/inventory-service/` | Rust + Axum + SeaORM |
| Frontend UI | `apps/inventory-admin/` | Ant Design Pro (React + TypeScript) |


## 設計変更

設計変更時、設計書の修正履歴も更新する

### レビュー指摘

`docs/qa/｛YYYYMMDD_HHmm.ss｝_qa.md` に以下の形式で追記
```markdown
レビュー対象：
SCR-001-dashboard.md(例)
xxxx

- Q1 2025/01/01 14:00 {あなたの名前}
指定場所：SCR-001-dashboard.mdの「ダッシュボードサマリー」セクション L20-30
指定内容：xxxxx

- Q2 2025/01/01 14:01  {あなたの名前}
指定場所：SCR-001-dashboard.mdの「ダッシュボードサマリー」セクション L20-30
指定内容：xxxxx

```

### レビュー回答
レビュー指摘の対応及び回答時
対象設計書を更新する。`docs/qa/｛YYYYMMDD_HHmm.ss｝_qa.md` 指摘場所の下に回答を以下の形式で追記

```markdown
- Q1 2025/01/01 14:00 {あなたの名前}
指定場所：SCR-001-dashboard.mdの「ダッシュボードサマリー」セクション L20-30
指定内容：xxxxx

Q1の回答 2025/01/01 14:02  {あなたの名前} 
回答内容：xxxxx
```

## plan作成時
###  github issue 作成依頼時
(front,backendのわけ labelつけ、また　phase 1-A, phase1-B など優先度もつけ）

## Issue対応フロー

### 1. ブランチ作成
- 新しいissueに対応するとき、ブランチを現在のbranchから対応用branch新規作成する
```bash
git fetch origin
```
作業ブランチ: feature/issue-<番号>-<概要>


### 2. 実装
- Issue ファイル (`docs/issues/issue-XXX-*.md`) を確認
- **1 Issue = 1 ブランチ**で対応
- コミットメッセージに Issue 番号を含める
- GitHub Issue も作成する

### 3. テスト・ビルド確認
- ビルドエラーがないことを確認
- テストケースが全て通ることを確認
- コードの動作を検証

### 4. 動作確認（ユーザー目視）
- **テスト・ビルド完了後、一旦停止する**
- ユーザーが目視で動作確認を行う
- **直接コミットは行わない** - ユーザーの確認・承認を待つ

### 5. コミット・プッシュ
```bash
git add <files>
git commit -m "feat(scope): description (issue-XXX)"
git push -u origin feature/issue-XXX-description
```

**コミットメッセージの形式:**
- `feat(scope): 機能追加の説明 (issue-XXX)`
- `fix(scope): バグ修正の説明 (issue-XXX)`
- `refactor(scope): リファクタリングの説明 (issue-XXX)`
- **Author**: jason.w

### 6. PR作成（Claude CLI で実行）
```bash
gh pr create --title "[Phase X Backend/Frontend] 機能名" \
  --body "## 概要\nIssue #X の実装\n\n## 実装内容\n- ...\n\nCloses #X" \
  --base develop
```

**重要事項:**
- **PRは必ずdevelopブランチへ提出する**
- PR本文に `Closes #X` を記載してIssueと紐付ける
- PRがマージされると自動的にIssueがcloseされる

### 7. PR承認・マージ（GitHub Web UI で実施）
- **Claude CLI では PR 作成まで**
- 承認・マージは GitHub Web UI で手動実施
- developブランチへマージ後、定期的にmainブランチへリリース

### 8. Issue対応完了の記録
- **PR マージ後**、`plan_issue.md` を更新
- 該当 Issue のステータスを「対応完了」に変更
- 完了日時とPR番号を記録

```markdown
## Issue一覧
docs/issues/issue-*.md を参照
個別のIssueファイルで管理

例:
- docs/issues/issue-001-backend-project-setup_complete.md
- docs/issues/issue-002-frontend-project-setup_complete.md
- docs/issues/issue-003-shipping-list-api_complete.md


```
