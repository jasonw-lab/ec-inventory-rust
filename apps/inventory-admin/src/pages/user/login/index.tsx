import { LockOutlined, UserOutlined } from '@ant-design/icons';
import { LoginForm, ProFormText } from '@ant-design/pro-components';
import { Helmet, history, useModel } from '@umijs/max';
import { Alert, App } from 'antd';
import { createStyles } from 'antd-style';
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { Footer } from '@/components';
import { login, TokenManager, getCurrentUser } from '@/services/auth';
import Settings from '../../../../config/defaultSettings';

// Logo path - use relative path from publicPath
const LOGO_PATH = process.env.NODE_ENV === 'production' ? '/ec-inventory/logo.svg' : '/logo.svg';

const useStyles = createStyles(({ token }) => {
  return {
    container: {
      display: 'flex',
      flexDirection: 'column',
      height: '100vh',
      overflow: 'auto',
      background: token.colorBgLayout,
    },
    content: {
      flex: 1,
      padding: '32px 0',
      display: 'flex',
      flexDirection: 'column',
      alignItems: 'center',
      justifyContent: 'center',
    },
    loginCard: {
      width: 400,
      padding: '24px 0',
    },
  };
});

type LoginErrorType = 'unauthorized' | 'disabled' | 'rate_limited' | 'server_error' | null;

const getErrorMessage = (errorType: LoginErrorType, retryAfter?: number): string => {
  switch (errorType) {
    case 'unauthorized':
      return 'ユーザー名またはパスワードが正しくありません';
    case 'disabled':
      return 'アカウントが無効化されています。管理者に連絡してください';
    case 'rate_limited':
      return `ログイン試行回数が上限に達しました。${retryAfter || 60}秒後に再試行してください`;
    case 'server_error':
      return 'システムエラーが発生しました。時間をおいて再試行してください';
    default:
      return '';
  }
};

const LoginMessage: React.FC<{
  errorType: LoginErrorType;
  retryAfter?: number;
}> = ({ errorType, retryAfter }) => {
  if (!errorType) return null;
  return (
    <Alert
      style={{ marginBottom: 24 }}
      message={getErrorMessage(errorType, retryAfter)}
      type="error"
      showIcon
    />
  );
};

const Login: React.FC = () => {
  const [errorType, setErrorType] = useState<LoginErrorType>(null);
  const [retryAfter, setRetryAfter] = useState<number>(0);
  const [submitting, setSubmitting] = useState(false);
  const { setInitialState } = useModel('@@initialState');
  const { styles } = useStyles();
  const { message } = App.useApp();
  const timerRef = useRef<ReturnType<typeof setInterval> | null>(null);

  // レート制限カウントダウン
  useEffect(() => {
    if (retryAfter > 0) {
      timerRef.current = setInterval(() => {
        setRetryAfter((prev) => {
          if (prev <= 1) {
            if (timerRef.current) {
              clearInterval(timerRef.current);
              timerRef.current = null;
            }
            setErrorType(null);
            return 0;
          }
          return prev - 1;
        });
      }, 1000);
    }
    return () => {
      if (timerRef.current) {
        clearInterval(timerRef.current);
      }
    };
  }, [retryAfter > 0]);

  const fetchUserInfo = useCallback(async () => {
    try {
      const userInfo = await getCurrentUser({ skipErrorHandler: true });
      if (userInfo) {
        flushSync(() => {
          setInitialState((s) => ({
            ...s,
            currentUser: userInfo,
          }));
        });
        return userInfo;
      }
    } catch {
      // ユーザー情報取得失敗
    }
    return undefined;
  }, [setInitialState]);

  const handleSubmit = async (values: AuthAPI.LoginParams) => {
    if (retryAfter > 0) return;

    setSubmitting(true);
    setErrorType(null);

    try {
      const result = await login(values);

      // トークン保存
      TokenManager.setAccessToken(result.access_token);
      TokenManager.setRefreshToken(result.refresh_token);

      message.success('ログインしました');

      // ユーザー情報取得
      await fetchUserInfo();

      // リダイレクト
      const urlParams = new URL(window.location.href).searchParams;
      const redirect = urlParams.get('redirect') || '/inventory/dashboard';
      history.replace(redirect);
    } catch (error: unknown) {
      const response = (error as { response?: Response })?.response;
      const status = response?.status;

      if (status === 401) {
        setErrorType('unauthorized');
      } else if (status === 403) {
        setErrorType('disabled');
      } else if (status === 429) {
        const retryHeader = response?.headers?.get('Retry-After');
        const seconds = retryHeader ? parseInt(retryHeader, 10) : 60;
        setRetryAfter(seconds);
        setErrorType('rate_limited');
      } else {
        setErrorType('server_error');
      }
    } finally {
      setSubmitting(false);
    }
  };

  // 認証済みの場合はダッシュボードにリダイレクト
  useEffect(() => {
    if (TokenManager.hasTokens()) {
      const urlParams = new URL(window.location.href).searchParams;
      const redirect = urlParams.get('redirect') || '/inventory/dashboard';
      history.replace(redirect);
    }
  }, []);

  const isRateLimited = retryAfter > 0;

  return (
    <div className={styles.container}>
      <Helmet>
        <title>ログイン - {Settings.title}</title>
      </Helmet>
      <div className={styles.content}>
        <div className={styles.loginCard}>
          <LoginForm
            contentStyle={{
              minWidth: 280,
              maxWidth: '75vw',
            }}
            logo={<img alt="logo" src={LOGO_PATH} />}
            title="在庫管理システム"
            subTitle="Inventory Management"
            onFinish={async (values) => {
              await handleSubmit(values as AuthAPI.LoginParams);
            }}
            submitter={{
              searchConfig: {
                submitText: isRateLimited ? `ログイン（${retryAfter}秒後）` : 'ログイン',
              },
              submitButtonProps: {
                loading: submitting,
                disabled: isRateLimited,
                size: 'large',
                style: { width: '100%' },
              },
            }}
          >
            <LoginMessage errorType={errorType} retryAfter={retryAfter} />

            <ProFormText
              name="username"
              fieldProps={{
                size: 'large',
                prefix: <UserOutlined />,
              }}
              placeholder="ユーザー名"
              rules={[
                {
                  required: true,
                  message: 'ユーザー名を入力してください',
                },
              ]}
            />
            <ProFormText.Password
              name="password"
              fieldProps={{
                size: 'large',
                prefix: <LockOutlined />,
              }}
              placeholder="パスワード"
              rules={[
                {
                  required: true,
                  message: 'パスワードを入力してください',
                },
              ]}
            />
          </LoginForm>
        </div>
      </div>
      <Footer />
    </div>
  );
};

export default Login;
