import {
  ModalForm,
  ProFormSelect,
  ProFormText,
} from '@ant-design/pro-components';
import { App } from 'antd';
import React from 'react';
import { createUser } from '@/services/auth';

interface CreateUserModalProps {
  open: boolean;
  onCancel: () => void;
  onSuccess: () => void;
}

const CreateUserModal: React.FC<CreateUserModalProps> = ({
  open,
  onCancel,
  onSuccess,
}) => {
  const { message } = App.useApp();

  const handleFinish = async (values: {
    username: string;
    password: string;
    confirmPassword: string;
    role: AuthAPI.UserRole;
  }) => {
    try {
      await createUser({
        username: values.username,
        password: values.password,
        role: values.role as Exclude<AuthAPI.UserRole, 'SERVICE'>,
      });
      onSuccess();
      return true;
    } catch (error: unknown) {
      const err = error as { response?: { status?: number; data?: { message?: string } } };
      if (err.response?.status === 409) {
        message.error('このユーザー名は既に使用されています');
      } else {
        message.error('ユーザーの作成に失敗しました');
      }
      return false;
    }
  };

  return (
    <ModalForm
      title="新規ユーザー作成"
      open={open}
      modalProps={{
        onCancel,
        destroyOnHidden: true,
        maskClosable: false,
      }}
      onFinish={handleFinish}
      width={480}
    >
      <ProFormText
        name="username"
        label="ユーザー名"
        placeholder="英数字とアンダースコアのみ"
        rules={[
          { required: true, message: 'ユーザー名を入力してください' },
          {
            min: 3,
            max: 64,
            message: '3〜64文字で入力してください',
          },
          {
            pattern: /^[A-Za-z0-9_]+$/,
            message: '英数字とアンダースコアのみ使用できます',
          },
        ]}
      />

      <ProFormText.Password
        name="password"
        label="パスワード"
        placeholder="8文字以上"
        extra="8文字以上で入力してください"
        rules={[
          { required: true, message: 'パスワードを入力してください' },
          { min: 8, message: 'パスワードは8文字以上で入力してください' },
        ]}
      />

      <ProFormText.Password
        name="confirmPassword"
        label="パスワード（確認）"
        placeholder="パスワードを再入力"
        dependencies={['password']}
        rules={[
          { required: true, message: 'パスワード（確認）を入力してください' },
          ({ getFieldValue }) => ({
            validator(_, value) {
              if (!value || getFieldValue('password') === value) {
                return Promise.resolve();
              }
              return Promise.reject(new Error('パスワードが一致しません'));
            },
          }),
        ]}
      />

      <ProFormSelect
        name="role"
        label="ロール"
        initialValue="OPERATOR"
        options={[
          { label: '管理者 (ADMIN)', value: 'ADMIN' },
          { label: 'オペレーター (OPERATOR)', value: 'OPERATOR' },
          { label: '閲覧者 (VIEWER)', value: 'VIEWER' },
        ]}
        rules={[{ required: true, message: 'ロールを選択してください' }]}
      />
    </ModalForm>
  );
};

export default CreateUserModal;
