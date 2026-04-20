import { LockOutlined } from '@ant-design/icons';
import {
  PageContainer,
  ProCard,
  ProDescriptions,
  ProForm,
  ProFormText,
} from '@ant-design/pro-components';
import { history, useIntl, useModel } from '@umijs/max';
import { App, Badge, Divider, Tag } from 'antd';
import React, { useState } from 'react';
import { changeMyPassword, logout, TokenManager } from '@/services/auth';

const roleColorMap: Record<AuthAPI.UserRole, string> = {
  ADMIN: 'red',
  OPERATOR: 'blue',
  VIEWER: 'green',
  SERVICE: 'orange',
};

const UserProfile: React.FC = () => {
  const intl = useIntl();
  const { initialState } = useModel('@@initialState');
  const { message } = App.useApp();
  const [submitting, setSubmitting] = useState(false);

  const currentUser = initialState?.currentUser as AuthAPI.CurrentUser | undefined;

  const roleLabelMap: Record<AuthAPI.UserRole, string> = {
    ADMIN: intl.formatMessage({ id: 'pages.system.role.admin' }),
    OPERATOR: intl.formatMessage({ id: 'pages.system.role.operator' }),
    VIEWER: intl.formatMessage({ id: 'pages.system.role.viewer' }),
    SERVICE: intl.formatMessage({ id: 'pages.system.role.service' }),
  };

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

      message.success(intl.formatMessage({ id: 'pages.system.profile.message.passwordChangeSuccess' }));

      try {
        await logout();
      } catch {
        // ignore logout error
      }
      TokenManager.clearTokens();

      setTimeout(() => { history.replace('/user/login'); }, 1500);
      return true;
    } catch (error: unknown) {
      const err = error as { response?: { status?: number } };
      if (err.response?.status === 401) {
        message.error(intl.formatMessage({ id: 'pages.system.profile.message.currentPasswordWrong' }));
      } else if (err.response?.status === 400) {
        message.error(intl.formatMessage({ id: 'pages.system.profile.message.passwordFormatInvalid' }));
      } else {
        message.error(intl.formatMessage({ id: 'pages.system.profile.message.passwordChangeFailed' }));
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
          {intl.formatMessage({ id: 'pages.system.profile.loading' })}
        </div>
      </PageContainer>
    );
  }

  return (
    <PageContainer title={intl.formatMessage({ id: 'pages.system.profile.title' })}>
      <ProCard
        title={intl.formatMessage({ id: 'pages.system.profile.section.profileInfo' })}
        style={{ marginBottom: 24 }}
      >
        <ProDescriptions column={1} labelStyle={{ width: 140 }}>
          <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.system.profile.label.username' })}>
            {currentUser.username}
          </ProDescriptions.Item>
          <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.system.profile.label.role' })}>
            <Tag color={roleColorMap[currentUser.role]}>
              {roleLabelMap[currentUser.role]}
            </Tag>
          </ProDescriptions.Item>
          <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.system.profile.label.accountStatus' })}>
            <Badge
              status={currentUser.is_active ? 'success' : 'default'}
              text={currentUser.is_active
                ? intl.formatMessage({ id: 'pages.system.profile.status.active' })
                : intl.formatMessage({ id: 'pages.system.profile.status.inactive' })
              }
            />
          </ProDescriptions.Item>
          <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.system.profile.label.createdAt' })}>
            {currentUser.created_at
              ? new Date(currentUser.created_at).toLocaleDateString('ja-JP')
              : '-'}
          </ProDescriptions.Item>
          <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.system.profile.label.lastLogin' })}>
            {currentUser.last_login_at
              ? new Date(currentUser.last_login_at).toLocaleString('ja-JP')
              : '-'}
          </ProDescriptions.Item>
        </ProDescriptions>
      </ProCard>

      <ProCard title={intl.formatMessage({ id: 'pages.system.profile.section.passwordChange' })}>
        <ProForm
          onFinish={handlePasswordChange}
          submitter={{
            searchConfig: {
              submitText: intl.formatMessage({ id: 'pages.system.profile.action.submitButton' }),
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
            label={intl.formatMessage({ id: 'pages.system.profile.label.currentPassword' })}
            placeholder={intl.formatMessage({ id: 'pages.system.profile.placeholder.currentPassword' })}
            rules={[
              { required: true, message: intl.formatMessage({ id: 'pages.system.profile.validate.currentPasswordRequired' }) },
            ]}
          />

          <Divider style={{ margin: '16px 0' }} />

          <ProFormText.Password
            name="newPassword"
            label={intl.formatMessage({ id: 'pages.system.profile.label.newPassword' })}
            placeholder={intl.formatMessage({ id: 'pages.system.profile.placeholder.newPassword' })}
            extra={intl.formatMessage({ id: 'pages.system.profile.extra.newPasswordLength' })}
            rules={[
              { required: true, message: intl.formatMessage({ id: 'pages.system.profile.validate.newPasswordRequired' }) },
              { min: 8, message: intl.formatMessage({ id: 'pages.system.profile.validate.passwordMin' }) },
            ]}
          />

          <ProFormText.Password
            name="confirmPassword"
            label={intl.formatMessage({ id: 'pages.system.profile.label.confirmPassword' })}
            placeholder={intl.formatMessage({ id: 'pages.system.profile.placeholder.confirmPassword' })}
            dependencies={['newPassword']}
            rules={[
              {
                required: true,
                message: intl.formatMessage({ id: 'pages.system.profile.validate.confirmPasswordRequired' }),
              },
              ({ getFieldValue }) => ({
                validator(_, value) {
                  if (!value || getFieldValue('newPassword') === value) {
                    return Promise.resolve();
                  }
                  return Promise.reject(
                    new Error(intl.formatMessage({ id: 'pages.system.profile.validate.passwordMismatch' })),
                  );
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
