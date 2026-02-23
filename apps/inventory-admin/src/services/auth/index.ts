import { request } from '@umijs/max';

const TOKEN_KEY = 'access_token';
const REFRESH_TOKEN_KEY = 'refresh_token';

/** トークン管理 */
export const TokenManager = {
  getAccessToken: (): string | null => {
    return localStorage.getItem(TOKEN_KEY);
  },
  setAccessToken: (token: string): void => {
    localStorage.setItem(TOKEN_KEY, token);
  },
  getRefreshToken: (): string | null => {
    return localStorage.getItem(REFRESH_TOKEN_KEY);
  },
  setRefreshToken: (token: string): void => {
    localStorage.setItem(REFRESH_TOKEN_KEY, token);
  },
  clearTokens: (): void => {
    localStorage.removeItem(TOKEN_KEY);
    localStorage.removeItem(REFRESH_TOKEN_KEY);
  },
  hasTokens: (): boolean => {
    return !!localStorage.getItem(TOKEN_KEY);
  },
};

/** ログイン POST /auth/login */
export async function login(params: AuthAPI.LoginParams) {
  return request<AuthAPI.LoginResult>('/auth/login', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    data: params,
    skipErrorHandler: true,
  });
}

/** ログアウト POST /auth/logout */
export async function logout() {
  const refreshToken = TokenManager.getRefreshToken();
  try {
    await request<void>('/auth/logout', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      data: { refresh_token: refreshToken },
      skipErrorHandler: true,
    });
  } finally {
    TokenManager.clearTokens();
  }
}

/** トークンリフレッシュ POST /auth/refresh */
export async function refreshToken() {
  const refreshTokenValue = TokenManager.getRefreshToken();
  if (!refreshTokenValue) {
    throw new Error('No refresh token');
  }
  return request<AuthAPI.RefreshResult>('/auth/refresh', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    data: { refresh_token: refreshTokenValue },
    skipErrorHandler: true,
  });
}

/** 現在のユーザー情報取得 GET /v1/admin/users/me */
export async function getCurrentUser(options?: { [key: string]: unknown }) {
  return request<AuthAPI.CurrentUser>('/v1/admin/users/me', {
    method: 'GET',
    ...(options || {}),
  });
}

/** ユーザー一覧取得 GET /v1/admin/users */
export async function getUsers(params: AuthAPI.UserListParams) {
  return request<AuthAPI.UserListResponse>('/v1/admin/users', {
    method: 'GET',
    params,
  });
}

/** ユーザー作成 POST /v1/admin/users */
export async function createUser(params: AuthAPI.CreateUserParams) {
  return request<AuthAPI.CurrentUser>('/v1/admin/users', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    data: params,
  });
}

/** ユーザー更新 PUT /v1/admin/users/{id} */
export async function updateUser(id: string, params: AuthAPI.UpdateUserParams) {
  return request<AuthAPI.CurrentUser>(`/v1/admin/users/${id}`, {
    method: 'PUT',
    headers: {
      'Content-Type': 'application/json',
    },
    data: params,
  });
}

/** パスワードリセット（管理者用） PUT /v1/admin/users/{id}/password */
export async function resetUserPassword(id: string, params: AuthAPI.ResetPasswordParams) {
  return request<void>(`/v1/admin/users/${id}/password`, {
    method: 'PUT',
    headers: {
      'Content-Type': 'application/json',
    },
    data: params,
  });
}

/** 自分のパスワード変更 PUT /v1/admin/users/me/password */
export async function changeMyPassword(params: AuthAPI.ChangePasswordParams) {
  return request<void>('/v1/admin/users/me/password', {
    method: 'PUT',
    headers: {
      'Content-Type': 'application/json',
    },
    data: params,
    skipErrorHandler: true,
  });
}
