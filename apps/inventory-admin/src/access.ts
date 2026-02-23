/**
 * @see https://umijs.org/docs/max/access#access
 * */
export default function access(
  initialState: { currentUser?: AuthAPI.CurrentUser } | undefined,
) {
  const { currentUser } = initialState ?? {};
  return {
    // ADMINロールのみアクセス可能
    canAdmin: currentUser?.role === 'ADMIN',
    // ADMIN/OPERATORロールがアクセス可能
    canOperator:
      currentUser?.role === 'ADMIN' || currentUser?.role === 'OPERATOR',
    // 認証済みユーザー全員がアクセス可能
    canView: !!currentUser,
  };
}
