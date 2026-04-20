import type { ActionType, ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProCard, ProDescriptions, ProTable } from '@ant-design/pro-components';
import { useIntl } from '@umijs/max';
import { Badge, Tag } from 'antd';
import React, { useRef, useState } from 'react';
import { getIdempotencyRecords } from '@/services/inventory/api';

const IdempotencyRecords: React.FC = () => {
  const intl = useIntl();
  const actionRef = useRef<ActionType>();
  const [selectedRecord, setSelectedRecord] = useState<InventoryAPI.IdempotencyRecord | null>(null);

  const statusMap: Record<string, { status: 'success' | 'warning' | 'error'; text: string }> = {
    APPLIED: { status: 'success', text: intl.formatMessage({ id: 'pages.inventory.idempotency.status.applied' }) },
    SKIPPED: { status: 'warning', text: intl.formatMessage({ id: 'pages.inventory.idempotency.status.skipped' }) },
    FAILED: { status: 'error', text: intl.formatMessage({ id: 'pages.inventory.idempotency.status.failed' }) },
  };

  const operationTypeMap: Record<string, { color: string; text: string }> = {
    DECREASE: { color: 'red', text: intl.formatMessage({ id: 'pages.inventory.idempotency.type.decrease' }) },
    COMPENSATE: { color: 'green', text: intl.formatMessage({ id: 'pages.inventory.idempotency.type.compensate' }) },
    INQUIRE: { color: 'blue', text: intl.formatMessage({ id: 'pages.inventory.idempotency.type.inquire' }) },
  };

  const columns: ProColumns<InventoryAPI.IdempotencyRecord>[] = [
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.operationId' }),
      dataIndex: 'operation_id',
      valueType: 'text',
      ellipsis: true,
      width: 220,
      copyable: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.operationType' }),
      dataIndex: 'operation_type',
      valueType: 'select',
      width: 120,
      valueEnum: {
        DECREASE: { text: intl.formatMessage({ id: 'pages.inventory.idempotency.type.decrease' }) },
        COMPENSATE: { text: intl.formatMessage({ id: 'pages.inventory.idempotency.type.compensate' }) },
        INQUIRE: { text: intl.formatMessage({ id: 'pages.inventory.idempotency.type.inquire' }) },
      },
      fieldProps: { mode: 'multiple' },
      render: (_, record) => {
        const info = operationTypeMap[record.operation_type] || {
          color: 'default',
          text: record.operation_type,
        };
        return <Tag color={info.color}>{info.text}</Tag>;
      },
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.skuId' }),
      dataIndex: 'sku_id',
      valueType: 'text',
      width: 100,
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.quantity' }),
      dataIndex: 'quantity',
      valueType: 'digit',
      width: 80,
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.status' }),
      dataIndex: 'status',
      valueType: 'select',
      width: 100,
      valueEnum: {
        APPLIED: { text: intl.formatMessage({ id: 'pages.inventory.idempotency.status.applied' }) },
        SKIPPED: { text: intl.formatMessage({ id: 'pages.inventory.idempotency.status.skipped' }) },
        FAILED: { text: intl.formatMessage({ id: 'pages.inventory.idempotency.status.failed' }) },
      },
      fieldProps: { mode: 'multiple' },
      render: (_, record) => {
        const info = statusMap[record.status] || { status: 'default' as const, text: record.status };
        return <Badge status={info.status} text={info.text} />;
      },
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.seenCount' }),
      dataIndex: 'seen_count',
      valueType: 'digit',
      width: 80,
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.createdAt' }),
      dataIndex: 'created_at',
      valueType: 'dateTime',
      width: 180,
      sorter: true,
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.idempotency.column.lastSeen' }),
      dataIndex: 'last_seen_at',
      valueType: 'dateTime',
      width: 180,
      hideInSearch: true,
    },
  ];

  return (
    <PageContainer
      header={{
        title: intl.formatMessage({ id: 'pages.inventory.idempotency.title' }),
        subTitle: intl.formatMessage({ id: 'pages.inventory.idempotency.subTitle' }),
      }}
    >
      <ProTable<InventoryAPI.IdempotencyRecord, InventoryAPI.IdempotencyListParams>
        headerTitle={intl.formatMessage({ id: 'pages.inventory.idempotency.headerTitle' })}
        actionRef={actionRef}
        rowKey="operation_id"
        search={{ labelWidth: 120 }}
        onRow={(record) => ({
          onClick: () => setSelectedRecord(record),
          style: {
            cursor: 'pointer',
            backgroundColor: selectedRecord?.operation_id === record.operation_id ? '#e6f7ff' : undefined,
          },
        })}
        request={async (params) => {
          let statuses: string | undefined;
          if (params.status) {
            statuses = Array.isArray(params.status) ? params.status.join(',') : params.status;
          }

          let operationTypes: string | undefined;
          if (params.operation_type) {
            operationTypes = Array.isArray(params.operation_type)
              ? params.operation_type.join(',')
              : params.operation_type;
          }

          const queryParams: InventoryAPI.IdempotencyListParams = {
            operation_id: params.operation_id,
            status: statuses,
            type: operationTypes,
            page: params.current || 1,
            per_page: params.pageSize || 20,
          };

          const response = await getIdempotencyRecords(queryParams);
          return {
            data: response.records,
            success: true,
            total: response.pagination.total_items,
          };
        }}
        columns={columns}
        pagination={{
          showSizeChanger: true,
          defaultPageSize: 20,
          pageSizeOptions: ['10', '20', '50', '100'],
        }}
      />

      {selectedRecord && (
        <ProCard
          title={intl.formatMessage({ id: 'pages.inventory.idempotency.modal.detailsTitle' })}
          style={{ marginTop: 16 }}
          extra={
            <a onClick={() => setSelectedRecord(null)}>
              {intl.formatMessage({ id: 'pages.inventory.idempotency.action.close' })}
            </a>
          }
        >
          <ProDescriptions<InventoryAPI.IdempotencyRecord>
            column={2}
            dataSource={selectedRecord}
            columns={[
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.operationId' }),
                dataIndex: 'operation_id',
                copyable: true,
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.operationType' }),
                dataIndex: 'operation_type',
                render: (_, record) => {
                  const info = operationTypeMap[record.operation_type];
                  return <Tag color={info?.color}>{info?.text || record.operation_type}</Tag>;
                },
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.skuId' }),
                dataIndex: 'sku_id',
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.quantity' }),
                dataIndex: 'quantity',
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.status' }),
                dataIndex: 'status',
                render: (_, record) => {
                  const info = statusMap[record.status];
                  return <Badge status={info?.status} text={info?.text || record.status} />;
                },
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.seenCount' }),
                dataIndex: 'seen_count',
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.createdAt' }),
                dataIndex: 'created_at',
                valueType: 'dateTime',
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.lastSeenAt' }),
                dataIndex: 'last_seen_at',
                valueType: 'dateTime',
              },
              {
                title: intl.formatMessage({ id: 'pages.inventory.idempotency.modal.errorMessage' }),
                dataIndex: 'error_message',
                span: 2,
                render: (_, record) => record.error_message || '-',
              },
            ]}
          />
        </ProCard>
      )}
    </PageContainer>
  );
};

export default IdempotencyRecords;
