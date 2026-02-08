import type { ActionType, ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProCard, ProDescriptions, ProTable } from '@ant-design/pro-components';
import { Badge, Tag } from 'antd';
import React, { useRef, useState } from 'react';
import { getIdempotencyRecords } from '@/services/inventory/api';

const statusMap: Record<string, { status: 'success' | 'warning' | 'error'; text: string }> = {
  APPLIED: { status: 'success', text: 'Applied' },
  SKIPPED: { status: 'warning', text: 'Skipped' },
  FAILED: { status: 'error', text: 'Failed' },
};

const operationTypeMap: Record<string, { color: string; text: string }> = {
  DECREASE: { color: 'red', text: 'Decrease' },
  COMPENSATE: { color: 'green', text: 'Compensate' },
  INQUIRE: { color: 'blue', text: 'Inquire' },
};

const IdempotencyRecords: React.FC = () => {
  const actionRef = useRef<ActionType>();
  const [selectedRecord, setSelectedRecord] = useState<InventoryAPI.IdempotencyRecord | null>(null);

  const columns: ProColumns<InventoryAPI.IdempotencyRecord>[] = [
    {
      title: 'Operation ID',
      dataIndex: 'operation_id',
      valueType: 'text',
      ellipsis: true,
      width: 220,
      copyable: true,
    },
    {
      title: 'Operation Type',
      dataIndex: 'operation_type',
      valueType: 'select',
      width: 120,
      valueEnum: {
        DECREASE: { text: 'Decrease' },
        COMPENSATE: { text: 'Compensate' },
        INQUIRE: { text: 'Inquire' },
      },
      fieldProps: {
        mode: 'multiple',
      },
      render: (_, record) => {
        const info = operationTypeMap[record.operation_type] || {
          color: 'default',
          text: record.operation_type,
        };
        return <Tag color={info.color}>{info.text}</Tag>;
      },
    },
    {
      title: 'SKU ID',
      dataIndex: 'sku_id',
      valueType: 'text',
      width: 100,
      hideInSearch: true,
    },
    {
      title: 'Quantity',
      dataIndex: 'quantity',
      valueType: 'digit',
      width: 80,
      hideInSearch: true,
    },
    {
      title: 'Status',
      dataIndex: 'status',
      valueType: 'select',
      width: 100,
      valueEnum: {
        APPLIED: { text: 'Applied' },
        SKIPPED: { text: 'Skipped' },
        FAILED: { text: 'Failed' },
      },
      fieldProps: {
        mode: 'multiple',
      },
      render: (_, record) => {
        const info = statusMap[record.status] || { status: 'default' as const, text: record.status };
        return <Badge status={info.status} text={info.text} />;
      },
    },
    {
      title: 'Seen Count',
      dataIndex: 'seen_count',
      valueType: 'digit',
      width: 80,
      hideInSearch: true,
    },
    {
      title: 'Created At',
      dataIndex: 'created_at',
      valueType: 'dateTime',
      width: 180,
      sorter: true,
      hideInSearch: true,
    },
    {
      title: 'Last Seen',
      dataIndex: 'last_seen_at',
      valueType: 'dateTime',
      width: 180,
      hideInSearch: true,
    },
  ];

  return (
    <PageContainer
      header={{
        title: 'Idempotency Records',
        subTitle: 'Operation idempotency investigation',
      }}
    >
      <ProTable<InventoryAPI.IdempotencyRecord, InventoryAPI.IdempotencyListParams>
        headerTitle="Idempotency Records"
        actionRef={actionRef}
        rowKey="operation_id"
        search={{
          labelWidth: 120,
        }}
        onRow={(record) => ({
          onClick: () => setSelectedRecord(record),
          style: {
            cursor: 'pointer',
            backgroundColor: selectedRecord?.operation_id === record.operation_id ? '#e6f7ff' : undefined,
          },
        })}
        request={async (params) => {
          // Handle multiple statuses
          let statuses: string | undefined;
          if (params.status) {
            if (Array.isArray(params.status)) {
              statuses = params.status.join(',');
            } else {
              statuses = params.status;
            }
          }

          // Handle multiple operation types
          let operationTypes: string | undefined;
          if (params.operation_type) {
            if (Array.isArray(params.operation_type)) {
              operationTypes = params.operation_type.join(',');
            } else {
              operationTypes = params.operation_type;
            }
          }

          const queryParams: InventoryAPI.IdempotencyListParams = {
            operation_id: params.operation_id,
            statuses,
            operation_types: operationTypes,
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
          title="Record Details"
          style={{ marginTop: 16 }}
          extra={
            <a onClick={() => setSelectedRecord(null)}>Close</a>
          }
        >
          <ProDescriptions<InventoryAPI.IdempotencyRecord>
            column={2}
            dataSource={selectedRecord}
            columns={[
              {
                title: 'Operation ID',
                dataIndex: 'operation_id',
                copyable: true,
              },
              {
                title: 'Operation Type',
                dataIndex: 'operation_type',
                render: (_, record) => {
                  const info = operationTypeMap[record.operation_type];
                  return <Tag color={info?.color}>{info?.text || record.operation_type}</Tag>;
                },
              },
              {
                title: 'SKU ID',
                dataIndex: 'sku_id',
              },
              {
                title: 'Quantity',
                dataIndex: 'quantity',
              },
              {
                title: 'Status',
                dataIndex: 'status',
                render: (_, record) => {
                  const info = statusMap[record.status];
                  return <Badge status={info?.status} text={info?.text || record.status} />;
                },
              },
              {
                title: 'Seen Count',
                dataIndex: 'seen_count',
              },
              {
                title: 'Created At',
                dataIndex: 'created_at',
                valueType: 'dateTime',
              },
              {
                title: 'Last Seen At',
                dataIndex: 'last_seen_at',
                valueType: 'dateTime',
              },
              {
                title: 'Error Message',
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
