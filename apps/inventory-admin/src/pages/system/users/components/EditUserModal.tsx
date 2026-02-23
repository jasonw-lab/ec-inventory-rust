import {
  ModalForm,
  ProFormRadio,
  ProFormSelect,
  ProFormText,
} from '@ant-design/pro-components';
import { App, Divider, Typography } from 'antd';
import React, { useEffect, useState } from 'react';
import { resetUserPassword, updateUser } from '@/services/auth';

const { Text } = Typography;

interface EditUserModalProps {
  open: boolean;
  user: AuthAPI.CurrentUser | null;
  currentUserId?: string;
  onCancel: () => void;
  onSuccess: (username: string, wasDeactivated: boolean) => void;
  onPasswordResetSuccess: () => void;
}

const EditUserModal: React.FC<EditUserModalProps> = ({
  open,
  user,
  currentUserId,
  onCancel,
  onSuccess,
  onPasswordResetSuccess,
}) => {
  const { message } = App.useApp();
  const [newPassword, setNewPassword] = useState('');

  const isSelf = user?.id === currentUserId;

  useEffect(() => {
    if (!open) {
      setNewPassword('');
    }
  }, [open]);

  const handleFinish = async (values: {
    role: AuthAPI.UserRole;
    is_active: boolean;
    newPassword?: string;
  }) => {
    if (!user) return false;

    try {
      const wasDeactivated = user.is_active && !values.is_active;

      // ユーザー情報更新
      await updateUser(user.id, {
        role: values.role as Exclude<AuthAPI.UserRole, 'SERVICE'>,
        is_active: values.is_active,
      });

      // パスワードリセット（入力がある場合のみ）
      if (values.newPassword && values.newPassword.length >= 8) {
        await resetUserPassword(user.id, { new_password: values.newPassword });
        onPasswordResetSuccess();
      }

      onSuccess(user.username, wasDeactivated);
      return true;
    } catch (error: unknown) {
      const err = error as { response?: { status?: number; data?: { message?: string } } };
      if (err.response?.status === 400) {
        message.error(err.response?.data?.message || '更新に失敗しました');
      } else if (err.response?.status === 409) {
        message.error('最後のADMINを無効化することはできません');
      } else {
        message.error('ユーザーの更新に失敗しました');
      }
      return false;
    }
  };

  if (!user) return null;

  return (
    <ModalForm
      title={`ユーザー編集: ${user.username}`}
      open={open}
      modalProps={{
        onCancel,
        destroyOnHidden: true,
        maskClosable: false,
      }}
      onFinish={handleFinish}
      width={480}
      initialValues={{
        role: user.role,
        is_active: user.is_active,
      }}
    >
      <ProFormText
        name="username_display"
        label="ユーザー名"
        initialValue={user.username}
        disabled
        fieldProps={{
          readOnly: true,
        }}
        extra="ユーザー名は変更できません"
      />

      <ProFormSelect
        name="role"
        label="ロール"
        disabled={isSelf}
        options={[
          { label: '管理者 (ADMIN)', value: 'ADMIN' },
          { label: 'オペレーター (OPERATOR)', value: 'OPERATOR' },
          { label: '閲覧者 (VIEWER)', value: 'VIEWER' },
        ]}
        rules={[{ required: true, message: 'ロールを選択してください' }]}
        extra={isSelf ? '自分自身のロールは変更できません' : undefined}
      />

      <ProFormRadio.Group
        name="is_active"
        label="状態"
        disabled={isSelf}
        options={[
          { label: '有効', value: true },
          { label: '無効', value: false },
        ]}
        rules={[{ required: true }]}
        extra={isSelf ? '自分自身を無効化することはできません' : undefined}
      />

      <Divider>パスワードリセット</Divider>

      <ProFormText.Password
        name="newPassword"
        label="新しいパスワード"
        placeholder="8文字以上（空欄の場合は変更なし）"
        fieldProps={{
          value: newPassword,
          onChange: (e) => setNewPassword(e.target.value),
        }}
        rules={[
          {
            validator: (_, value) => {
              if (value && value.length > 0 && value.length < 8) {
                return Promise.reject(new Error('パスワードは8文字以上で入力してください'));
              }
              return Promise.resolve();
            },
          },
        ]}
      />
      <Text type="secondary" style={{ fontSize: 12 }}>
        空欄の場合、パスワードは変更されません
      </Text>
    </ModalForm>
  );
};

export default EditUserModal;
