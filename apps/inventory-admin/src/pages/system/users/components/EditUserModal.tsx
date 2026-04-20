import {
  ModalForm,
  ProFormRadio,
  ProFormSelect,
  ProFormText,
} from '@ant-design/pro-components';
import { useIntl } from '@umijs/max';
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
  const intl = useIntl();
  const { message } = App.useApp();
  const [newPassword, setNewPassword] = useState('');

  const isSelf = user?.id === currentUserId;

  useEffect(() => {
    if (!open) setNewPassword('');
  }, [open]);

  const handleFinish = async (values: {
    role: AuthAPI.UserRole;
    is_active: boolean;
    newPassword?: string;
  }) => {
    if (!user) return false;

    try {
      const wasDeactivated = user.is_active && !values.is_active;

      await updateUser(user.id, {
        role: values.role as Exclude<AuthAPI.UserRole, 'SERVICE'>,
        is_active: values.is_active,
      });

      if (values.newPassword && values.newPassword.length >= 8) {
        await resetUserPassword(user.id, { new_password: values.newPassword });
        onPasswordResetSuccess();
      }

      onSuccess(user.username, wasDeactivated);
      return true;
    } catch (error: unknown) {
      const err = error as { response?: { status?: number; data?: { message?: string } } };
      if (err.response?.status === 400) {
        message.error(
          intl.formatMessage(
            { id: 'pages.system.users.edit.message.updateFailed' },
            { msg: err.response?.data?.message || intl.formatMessage({ id: 'pages.system.users.edit.message.updateError' }) },
          ),
        );
      } else if (err.response?.status === 409) {
        message.error(intl.formatMessage({ id: 'pages.system.users.edit.message.cannotDeactivateLastAdmin' }));
      } else {
        message.error(intl.formatMessage({ id: 'pages.system.users.edit.message.updateError' }));
      }
      return false;
    }
  };

  if (!user) return null;

  return (
    <ModalForm
      title={intl.formatMessage({ id: 'pages.system.users.edit.modal.title' }, { username: user.username })}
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
        label={intl.formatMessage({ id: 'pages.system.users.edit.label.username' })}
        initialValue={user.username}
        disabled
        fieldProps={{ readOnly: true }}
        extra={intl.formatMessage({ id: 'pages.system.users.edit.extra.usernameReadonly' })}
      />

      <ProFormSelect
        name="role"
        label={intl.formatMessage({ id: 'pages.system.users.edit.label.role' })}
        disabled={isSelf}
        options={[
          { label: intl.formatMessage({ id: 'pages.system.users.edit.option.admin' }), value: 'ADMIN' },
          { label: intl.formatMessage({ id: 'pages.system.users.edit.option.operator' }), value: 'OPERATOR' },
          { label: intl.formatMessage({ id: 'pages.system.users.edit.option.viewer' }), value: 'VIEWER' },
        ]}
        rules={[{ required: true, message: intl.formatMessage({ id: 'pages.system.users.edit.validate.roleRequired' }) }]}
        extra={isSelf ? intl.formatMessage({ id: 'pages.system.users.edit.extra.cannotChangeSelfRole' }) : undefined}
      />

      <ProFormRadio.Group
        name="is_active"
        label={intl.formatMessage({ id: 'pages.system.users.edit.label.status' })}
        disabled={isSelf}
        options={[
          { label: intl.formatMessage({ id: 'pages.system.users.edit.option.active' }), value: true },
          { label: intl.formatMessage({ id: 'pages.system.users.edit.option.inactive' }), value: false },
        ]}
        rules={[{ required: true }]}
        extra={isSelf ? intl.formatMessage({ id: 'pages.system.users.edit.extra.cannotDeactivateSelf' }) : undefined}
      />

      <Divider>{intl.formatMessage({ id: 'pages.system.users.edit.section.passwordReset' })}</Divider>

      <ProFormText.Password
        name="newPassword"
        label={intl.formatMessage({ id: 'pages.system.users.edit.label.newPassword' })}
        placeholder={intl.formatMessage({ id: 'pages.system.users.edit.placeholder.newPassword' })}
        fieldProps={{
          value: newPassword,
          onChange: (e) => setNewPassword(e.target.value),
        }}
        rules={[
          {
            validator: (_, value) => {
              if (value && value.length > 0 && value.length < 8) {
                return Promise.reject(
                  new Error(intl.formatMessage({ id: 'pages.system.users.edit.validate.passwordMin' })),
                );
              }
              return Promise.resolve();
            },
          },
        ]}
      />
      <Text type="secondary" style={{ fontSize: 12 }}>
        {intl.formatMessage({ id: 'pages.system.users.edit.extra.passwordOptional' })}
      </Text>
    </ModalForm>
  );
};

export default EditUserModal;
