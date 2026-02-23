declare namespace AuthAPI {
  /** ユーザーロール */
  type UserRole = 'ADMIN' | 'OPERATOR' | 'VIEWER' | 'SERVICE';

  /** 現在のユーザー情報 */
  type CurrentUser = {
    id: string;
    username: string;
    role: UserRole;
    is_active: boolean;
    last_login_at: string | null;
    created_at: string;
    updated_at?: string;
  };

  /** ログインリクエスト */
  type LoginParams = {
    username: string;
    password: string;
  };

  /** ログインレスポンス */
  type LoginResult = {
    access_token: string;
    refresh_token: string;
    token_type: string;
    expires_in: number;
  };

  /** トークンリフレッシュレスポンス */
  type RefreshResult = {
    access_token: string;
    expires_in: number;
  };

  /** ページネーション情報 */
  type Pagination = {
    current_page: number;
    per_page: number;
    total_items: number;
    total_pages: number;
  };

  /** ユーザー一覧レスポンス */
  type UserListResponse = {
    items: CurrentUser[];
    pagination: Pagination;
  };

  /** ユーザー一覧リクエストパラメータ */
  type UserListParams = {
    username?: string;
    role?: UserRole | '';
    is_active?: boolean | '';
    page?: number;
    per_page?: number;
  };

  /** ユーザー作成リクエスト */
  type CreateUserParams = {
    username: string;
    password: string;
    role: Exclude<UserRole, 'SERVICE'>;
  };

  /** ユーザー更新リクエスト */
  type UpdateUserParams = {
    role?: Exclude<UserRole, 'SERVICE'>;
    is_active?: boolean;
  };

  /** パスワード変更リクエスト（管理者用） */
  type ResetPasswordParams = {
    new_password: string;
  };

  /** パスワード変更リクエスト（自分用） */
  type ChangePasswordParams = {
    current_password: string;
    new_password: string;
  };

  /** APIエラーレスポンス */
  type ErrorResponse = {
    error: string;
    message: string;
    details?: Record<string, string>;
  };
}
