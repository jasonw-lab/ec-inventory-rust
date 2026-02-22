import { LockOutlined } from '@ant-design/icons';
import {
  PageContainer,
  ProCard,
  ProDescriptions,
  ProForm,
  ProFormText,
} from '@ant-design/pro-components';
import { history, useModel } from '@umijs/max';
import { App, Badge, Divider, Tag } from 'antd';
import React, { useState } from 'react';
import { changeMyPassword, logout, TokenManager } from '@/services/auth';

const roleColorMap: Record<AuthAPI.UserRole, string> = {
  ADMIN: 'red',
  OPERATOR: 'blue',
  VIEWER: 'green',
  SERVICE: 'orange',
};

const roleLabelMap: Record<AuthAPI.UserRole, string> = {
  ADMIN: '管理者',
  OPERATOR: 'オペレーター',
  VIEWER: '閲覧者',
  SERVICE: 'サービス',
};

const UserProfile: React.FC = () => {
  const { initialState } = useModel('@@initialState');
  const { message } = App.useApp();
  const [submitting, setSubmitting] = useState(false);

  const currentUser = initialState?.currentUser as AuthAPI.CurrentUser | undefined;

  const handlePasswordChange = async (values: {
    currentPassword: string;
    newPassword: string;
    confirmPassword: string;
  }) => {
    setSubmitting(true);
    try {
      await changeMyPassword({
        current_password: values.currentPassword,
        new_password: values.newPassword,
      });

      message.success('パスワードを変更しました。再ログインしてください');

      // ログアウト処理
      try {
        await logout();
      } catch {
        // ログアウトエラーは無視
      }
      TokenManager.clearTokens();

      // ログイン画面にリダイレクト
      setTimeout(() => {
        history.replace('/user/login');
      }, 1500);

      return true;
    } catch (error: unknown) {
      const err = error as { response?: { status?: number } };
      if (err.response?.status === 401) {
        message.error('現在のパスワードが正しくありません');
      } else if (err.response?.status === 400) {
        message.error('パスワードの形式が正しくありません');
      } else {
        message.error('パスワードの変更に失敗しました');
      }
      return false;
    } finally {
      setSubmitting(false);
    }
  };

  if (!currentUser) {
    return (
      <PageContainer>
        <div style={{ textAlign: 'center', padding: 50 }}>
          ユーザー情報を読み込み中...
        </div>
      </PageContainer>
    );
  }

  return (
    <PageContainer title="マイプロフィール">
      <ProCard title="プロフィール情報" style={{ marginBottom: 24 }}>
        <ProDescriptions column={1} labelStyle={{ width: 140 }}>
          <ProDescriptions.Item label="ユーザー名">
            {currentUser.username}
          </ProDescriptions.Item>
          <ProDescriptions.Item label="ロール">
            <Tag color={roleColorMap[currentUser.role]}>
              {roleLabelMap[currentUser.role]}
            </Tag>
          </ProDescriptions.Item>
          <ProDescriptions.Item label="アカウント状態">
            <Badge
              status={currentUser.is_active ? 'success' : 'default'}
              text={currentUser.is_active ? '有効' : '無効'}
            />
          </ProDescriptions.Item>
          <ProDescriptions.Item label="作成日">
            {currentUser.created_at
              ? new Date(currentUser.created_at).toLocaleDateString('ja-JP')
              : '-'}
          </ProDescriptions.Item>
          <ProDescriptions.Item label="最終ログイン">
            {currentUser.last_login_at
              ? new Date(currentUser.last_login_at).toLocaleString('ja-JP')
              : '-'}
          </ProDescriptions.Item>
        </ProDescriptions>
      </ProCard>

      <ProCard title="パスワード変更">
        <ProForm
          onFinish={handlePasswordChange}
          submitter={{
            searchConfig: {
              submitText: 'パスワードを変更',
            },
            render: (_, dom) => dom.pop(),
            submitButtonProps: {
              loading: submitting,
              icon: <LockOutlined />,
            },
          }}
          layout="vertical"
          style={{ maxWidth: 400 }}
        >
          <ProFormText.Password
            name="currentPassword"
            label="現在のパスワード"
            placeholder="現在のパスワードを入力"
            rules={[
              { required: true, message: '現在のパスワードを入力してください' },
            ]}
          />

          <Divider style={{ margin: '16px 0' }} />

          <ProFormText.Password
            name="newPassword"
            label="新しいパスワード"
            placeholder="8文字以上"
            extra="8文字以上で入力してください"
            rules={[
              { required: true, message: '新しいパスワードを入力してください' },
              { min: 8, message: 'パスワードは8文字以上で入力してください' },
            ]}
          />

          <ProFormText.Password
            name="confirmPassword"
            label="新しいパスワード（確認）"
            placeholder="新しいパスワードを再入力"
            dependencies={['newPassword']}
            rules={[
              {
                required: true,
                message: '新しいパスワード（確認）を入力してください',
              },
              ({ getFieldValue }) => ({
                validator(_, value) {
                  if (!value || getFieldValue('newPassword') === value) {
                    return Promise.resolve();
                  }
                  return Promise.reject(new Error('パスワードが一致しません'));
                },
              }),
            ]}
          />
        </ProForm>
      </ProCard>
    </PageContainer>
  );
};

export default UserProfile;
