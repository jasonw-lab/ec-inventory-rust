import { PlusOutlined } from '@ant-design/icons';
import type { ActionType, ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProTable } from '@ant-design/pro-components';
import { useAccess, useIntl, useModel } from '@umijs/max';
import { App, Badge, Button, Space, Tag } from 'antd';
import React, { useRef, useState } from 'react';
import { getUsers } from '@/services/auth';
import CreateUserModal from './components/CreateUserModal';
import EditUserModal from './components/EditUserModal';

const roleColorMap: Record<AuthAPI.UserRole, string> = {
  ADMIN: 'red',
  OPERATOR: 'blue',
  VIEWER: 'green',
  SERVICE: 'orange',
};

const UserManagement: React.FC = () => {
  const intl = useIntl();
  const actionRef = useRef<ActionType>();
  const [createModalOpen, setCreateModalOpen] = useState(false);
  const [editModalOpen, setEditModalOpen] = useState(false);
  const [currentUser, setCurrentUser] = useState<AuthAPI.CurrentUser | null>(null);
  const { message } = App.useApp();
  const access = useAccess();
  const { initialState } = useModel('@@initialState');
  const currentUserId = initialState?.currentUser?.id;
  const isDemo = initialState?.currentUser?.username === 'demo';

  const roleLabelMap: Record<AuthAPI.UserRole, string> = {
    ADMIN: intl.formatMessage({ id: 'pages.system.role.admin' }),
    OPERATOR: intl.formatMessage({ id: 'pages.system.role.operator' }),
    VIEWER: intl.formatMessage({ id: 'pages.system.role.viewer' }),
    SERVICE: intl.formatMessage({ id: 'pages.system.role.service' }),
  };

  const handleCreateSuccess = () => {
    message.success(intl.formatMessage({ id: 'pages.system.users.message.createSuccess' }));
    setCreateModalOpen(false);
    actionRef.current?.reload();
  };

  const handleEditSuccess = (username: string, wasDeactivated: boolean) => {
    if (wasDeactivated) {
      message.success(
        intl.formatMessage(
          { id: 'pages.system.users.message.deactivateSuccess' },
          { username },
        ),
      );
    } else {
      message.success(
        intl.formatMessage(
          { id: 'pages.system.users.message.updateSuccess' },
          { username },
        ),
      );
    }
    setEditModalOpen(false);
    setCurrentUser(null);
    actionRef.current?.reload();
  };

  const handlePasswordResetSuccess = () => {
    message.success(intl.formatMessage({ id: 'pages.system.users.message.passwordResetSuccess' }));
  };

  const columns: ProColumns<AuthAPI.CurrentUser>[] = [
    {
      title: '#',
      dataIndex: 'index',
      valueType: 'indexBorder',
      width: 48,
      search: false,
    },
    {
      title: intl.formatMessage({ id: 'pages.system.users.column.username' }),
      dataIndex: 'username',
      sorter: true,
      ellipsis: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.system.users.column.role' }),
      dataIndex: 'role',
      sorter: true,
      valueType: 'select',
      valueEnum: {
        '': { text: intl.formatMessage({ id: 'pages.system.users.filter.all' }) },
        ADMIN: { text: intl.formatMessage({ id: 'pages.system.role.admin' }) },
        OPERATOR: { text: intl.formatMessage({ id: 'pages.system.role.operator' }) },
        VIEWER: { text: intl.formatMessage({ id: 'pages.system.role.viewer' }) },
        SERVICE: { text: intl.formatMessage({ id: 'pages.system.role.service' }) },
      },
      render: (_, record) => (
        <Tag color={roleColorMap[record.role]}>{roleLabelMap[record.role]}</Tag>
      ),
    },
    {
      title: intl.formatMessage({ id: 'pages.system.users.column.status' }),
      dataIndex: 'is_active',
      sorter: true,
      valueType: 'select',
      valueEnum: {
        '': { text: intl.formatMessage({ id: 'pages.system.users.filter.all' }) },
        true: { text: intl.formatMessage({ id: 'pages.system.users.filter.active' }) },
        false: { text: intl.formatMessage({ id: 'pages.system.users.filter.inactive' }) },
      },
      render: (_, record) => (
        <Badge
          status={record.is_active ? 'success' : 'default'}
          text={record.is_active
            ? intl.formatMessage({ id: 'pages.system.users.status.active' })
            : intl.formatMessage({ id: 'pages.system.users.status.inactive' })
          }
        />
      ),
    },
    {
      title: intl.formatMessage({ id: 'pages.system.users.column.lastLogin' }),
      dataIndex: 'last_login_at',
      valueType: 'dateTime',
      sorter: true,
      search: false,
      render: (_, record) =>
        record.last_login_at
          ? new Date(record.last_login_at).toLocaleString('ja-JP')
          : '-',
    },
    {
      title: intl.formatMessage({ id: 'pages.system.users.column.actions' }),
      valueType: 'option',
      width: 80,
      render: (_, record) => {
        if (record.role === 'SERVICE') return null;
        if (isDemo && record.role === 'ADMIN') return null;
        return (
          <Space>
            <a
              onClick={() => {
                setCurrentUser(record);
                setEditModalOpen(true);
              }}
            >
              {intl.formatMessage({ id: 'pages.system.users.action.edit' })}
            </a>
          </Space>
        );
      },
    },
  ];

  if (!access.canAdmin) {
    return (
      <PageContainer>
        <div style={{ textAlign: 'center', padding: 50 }}>
          {intl.formatMessage({ id: 'pages.system.users.message.accessDenied' })}
        </div>
      </PageContainer>
    );
  }

  return (
    <PageContainer>
      <ProTable<AuthAPI.CurrentUser>
        headerTitle={intl.formatMessage({ id: 'pages.system.users.headerTitle' })}
        actionRef={actionRef}
        rowKey="id"
        toolBarRender={() => [
          <Button
            type="primary"
            key="create"
            onClick={() => setCreateModalOpen(true)}
            icon={<PlusOutlined />}
          >
            {intl.formatMessage({ id: 'pages.system.users.action.createUser' })}
          </Button>,
        ]}
        request={async (params) => {
          const { username, role, is_active, current, pageSize } = params;

          let isActiveValue: boolean | '' = '';
          if (is_active === 'true' || is_active === true) {
            isActiveValue = true;
          } else if (is_active === 'false' || is_active === false) {
            isActiveValue = false;
          }

          const response = await getUsers({
            username: username || undefined,
            role: role || '',
            is_active: isActiveValue,
            page: current || 1,
            per_page: pageSize || 20,
          });

          return {
            data: response.items,
            success: true,
            total: response.pagination.total_items,
          };
        }}
        columns={columns}
        pagination={{
          defaultPageSize: 20,
          showSizeChanger: true,
          showTotal: (total) =>
            intl.formatMessage({ id: 'pages.system.users.pagination.total' }, { total }),
        }}
        search={{ labelWidth: 'auto' }}
      />

      <CreateUserModal
        open={createModalOpen}
        onCancel={() => setCreateModalOpen(false)}
        onSuccess={handleCreateSuccess}
      />

      <EditUserModal
        open={editModalOpen}
        user={currentUser}
        currentUserId={currentUserId}
        onCancel={() => {
          setEditModalOpen(false);
          setCurrentUser(null);
        }}
        onSuccess={handleEditSuccess}
        onPasswordResetSuccess={handlePasswordResetSuccess}
      />
    </PageContainer>
  );
};

export default UserManagement;
