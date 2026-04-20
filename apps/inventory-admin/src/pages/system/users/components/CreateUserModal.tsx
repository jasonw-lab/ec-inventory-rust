import {
  ModalForm,
  ProFormSelect,
  ProFormText,
} from '@ant-design/pro-components';
import { useIntl } from '@umijs/max';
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
  const intl = useIntl();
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
        message.error(intl.formatMessage({ id: 'pages.system.users.create.message.usernameTaken' }));
      } else {
        message.error(intl.formatMessage({ id: 'pages.system.users.create.message.createFailed' }));
      }
      return false;
    }
  };

  return (
    <ModalForm
      title={intl.formatMessage({ id: 'pages.system.users.create.modal.title' })}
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
        label={intl.formatMessage({ id: 'pages.system.users.create.label.username' })}
        placeholder={intl.formatMessage({ id: 'pages.system.users.create.placeholder.username' })}
        rules={[
          { required: true, message: intl.formatMessage({ id: 'pages.system.users.create.validate.usernameRequired' }) },
          {
            min: 3,
            max: 64,
            message: intl.formatMessage({ id: 'pages.system.users.create.validate.usernameLength' }),
          },
          {
            pattern: /^[A-Za-z0-9_]+$/,
            message: intl.formatMessage({ id: 'pages.system.users.create.validate.usernamePattern' }),
          },
        ]}
      />

      <ProFormText.Password
        name="password"
        label={intl.formatMessage({ id: 'pages.system.users.create.label.password' })}
        placeholder={intl.formatMessage({ id: 'pages.system.users.create.placeholder.password' })}
        extra={intl.formatMessage({ id: 'pages.system.users.create.extra.passwordLength' })}
        rules={[
          { required: true, message: intl.formatMessage({ id: 'pages.system.users.create.validate.passwordRequired' }) },
          { min: 8, message: intl.formatMessage({ id: 'pages.system.users.create.validate.passwordMin' }) },
        ]}
      />

      <ProFormText.Password
        name="confirmPassword"
        label={intl.formatMessage({ id: 'pages.system.users.create.label.confirmPassword' })}
        placeholder={intl.formatMessage({ id: 'pages.system.users.create.placeholder.confirmPassword' })}
        dependencies={['password']}
        rules={[
          { required: true, message: intl.formatMessage({ id: 'pages.system.users.create.validate.confirmPasswordRequired' }) },
          ({ getFieldValue }) => ({
            validator(_, value) {
              if (!value || getFieldValue('password') === value) {
                return Promise.resolve();
              }
              return Promise.reject(
                new Error(intl.formatMessage({ id: 'pages.system.users.create.validate.passwordMismatch' })),
              );
            },
          }),
        ]}
      />

      <ProFormSelect
        name="role"
        label={intl.formatMessage({ id: 'pages.system.users.create.label.role' })}
        initialValue="OPERATOR"
        options={[
          { label: intl.formatMessage({ id: 'pages.system.users.create.option.admin' }), value: 'ADMIN' },
          { label: intl.formatMessage({ id: 'pages.system.users.create.option.operator' }), value: 'OPERATOR' },
          { label: intl.formatMessage({ id: 'pages.system.users.create.option.viewer' }), value: 'VIEWER' },
        ]}
        rules={[{ required: true, message: intl.formatMessage({ id: 'pages.system.users.create.validate.roleRequired' }) }]}
      />
    </ModalForm>
  );
};

export default CreateUserModal;
