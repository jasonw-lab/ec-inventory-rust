import { PlusOutlined } from '@ant-design/icons';
import type { ActionType, ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProTable } from '@ant-design/pro-components';
import { useAccess, useModel } from '@umijs/max';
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

const roleLabelMap: Record<AuthAPI.UserRole, string> = {
  ADMIN: '管理者',
  OPERATOR: 'オペレーター',
  VIEWER: '閲覧者',
  SERVICE: 'サービス',
};

const UserManagement: React.FC = () => {
  const actionRef = useRef<ActionType>();
  const [createModalOpen, setCreateModalOpen] = useState(false);
  const [editModalOpen, setEditModalOpen] = useState(false);
  const [currentUser, setCurrentUser] = useState<AuthAPI.CurrentUser | null>(null);
  const { message } = App.useApp();
  const access = useAccess();
  const { initialState } = useModel('@@initialState');
  const currentUserId = initialState?.currentUser?.id;
  const isDemo = initialState?.currentUser?.username === 'demo';

  const handleCreateSuccess = () => {
    message.success('ユーザーを作成しました');
    setCreateModalOpen(false);
    actionRef.current?.reload();
  };

  const handleEditSuccess = (username: string, wasDeactivated: boolean) => {
    if (wasDeactivated) {
      message.success(`ユーザー「${username}」を無効化しました（全セッション切断済み）`);
    } else {
      message.success(`ユーザー「${username}」を更新しました`);
    }
    setEditModalOpen(false);
    setCurrentUser(null);
    actionRef.current?.reload();
  };

  const handlePasswordResetSuccess = () => {
    message.success('パスワードをリセットしました（全セッション切断済み）');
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
      title: 'ユーザー名',
      dataIndex: 'username',
      sorter: true,
      ellipsis: true,
    },
    {
      title: 'ロール',
      dataIndex: 'role',
      sorter: true,
      valueType: 'select',
      valueEnum: {
        '': { text: '全て' },
        ADMIN: { text: '管理者' },
        OPERATOR: { text: 'オペレーター' },
        VIEWER: { text: '閲覧者' },
        SERVICE: { text: 'サービス' },
      },
      render: (_, record) => (
        <Tag color={roleColorMap[record.role]}>{roleLabelMap[record.role]}</Tag>
      ),
    },
    {
      title: '状態',
      dataIndex: 'is_active',
      sorter: true,
      valueType: 'select',
      valueEnum: {
        '': { text: '全て' },
        true: { text: '有効' },
        false: { text: '無効' },
      },
      render: (_, record) => (
        <Badge
          status={record.is_active ? 'success' : 'default'}
          text={record.is_active ? '有効' : '無効'}
        />
      ),
    },
    {
      title: '最終ログイン',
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
      title: '操作',
      valueType: 'option',
      width: 80,
      render: (_, record) => {
        // SERVICEロールは編集ボタン非表示
        if (record.role === 'SERVICE') {
          return null;
        }
        // demoユーザーはADMINユーザーを編集不可
        if (isDemo && record.role === 'ADMIN') {
          return null;
        }
        return (
          <Space>
            <a
              onClick={() => {
                setCurrentUser(record);
                setEditModalOpen(true);
              }}
            >
              編集
            </a>
          </Space>
        );
      },
    },
  ];

  // ADMIN以外はアクセス不可
  if (!access.canAdmin) {
    return (
      <PageContainer>
        <div style={{ textAlign: 'center', padding: 50 }}>
          このページにアクセスする権限がありません
        </div>
      </PageContainer>
    );
  }

  return (
    <PageContainer>
      <ProTable<AuthAPI.CurrentUser>
        headerTitle="ユーザー管理"
        actionRef={actionRef}
        rowKey="id"
        toolBarRender={() => [
          <Button
            type="primary"
            key="create"
            onClick={() => setCreateModalOpen(true)}
            icon={<PlusOutlined />}
          >
            新規ユーザー
          </Button>,
        ]}
        request={async (params) => {
          const { username, role, is_active, current, pageSize } = params;

          // is_activeの値を変換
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
          showTotal: (total) => `全${total}件`,
        }}
        search={{
          labelWidth: 'auto',
        }}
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
