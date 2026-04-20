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
    // ADMINかつdemoユーザー以外（在庫管理・システム管理以外のメニューに使用）
    canFullMenu: currentUser?.role === 'ADMIN' && currentUser?.username !== 'demo',
  };
}
