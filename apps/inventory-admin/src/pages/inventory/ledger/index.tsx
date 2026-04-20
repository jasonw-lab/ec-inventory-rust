import type { ActionType, ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProTable } from '@ant-design/pro-components';
import { history, useIntl } from '@umijs/max';
import { Button, message, Tag } from 'antd';
import { DownloadOutlined } from '@ant-design/icons';
import React, { useRef } from 'react';
import { getLedgerList, exportLedgerCsv } from '@/services/inventory/api';

const LedgerList: React.FC = () => {
  const intl = useIntl();
  const actionRef = useRef<ActionType>();
  const searchParamsRef = useRef<InventoryAPI.LedgerListParams>({});

  const operationTypeMap: Record<string, { color: string; text: string }> = {
    DECREASE: { color: 'red', text: intl.formatMessage({ id: 'pages.inventory.ledger.type.decrease' }) },
    COMPENSATE: { color: 'green', text: intl.formatMessage({ id: 'pages.inventory.ledger.type.compensate' }) },
    ADJUSTMENT: { color: 'blue', text: intl.formatMessage({ id: 'pages.inventory.ledger.type.adjustment' }) },
    INITIAL_LOAD: { color: 'default', text: intl.formatMessage({ id: 'pages.inventory.ledger.type.initialLoad' }) },
  };

  const handleExport = async () => {
    try {
      const blob = await exportLedgerCsv(searchParamsRef.current);
      const url = window.URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = `ledger_export_${new Date().toISOString().slice(0, 10)}.csv`;
      document.body.appendChild(link);
      link.click();
      document.body.removeChild(link);
      window.URL.revokeObjectURL(url);
      message.success(intl.formatMessage({ id: 'pages.inventory.ledger.message.exportSuccess' }));
    } catch {
      message.error(intl.formatMessage({ id: 'pages.inventory.ledger.message.exportFailed' }));
    }
  };

  const columns: ProColumns<InventoryAPI.LedgerEntry>[] = [
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.dateTime' }),
      dataIndex: 'created_at',
      valueType: 'dateTime',
      sorter: true,
      hideInSearch: true,
      width: 180,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.dateRange' }),
      dataIndex: 'dateRange',
      valueType: 'dateTimeRange',
      hideInTable: true,
      search: {
        transform: (value) => ({
          start_date: value?.[0],
          end_date: value?.[1],
        }),
      },
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.skuId' }),
      dataIndex: 'sku_id',
      valueType: 'text',
      width: 120,
      render: (_, record) => (
        <a onClick={() => history.push(`/inventory/detail/${record.sku_id}`)}>
          {record.sku_id}
        </a>
      ),
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.operationType' }),
      dataIndex: 'operation_type',
      valueType: 'select',
      width: 130,
      valueEnum: {
        DECREASE: { text: intl.formatMessage({ id: 'pages.inventory.ledger.type.decrease' }) },
        COMPENSATE: { text: intl.formatMessage({ id: 'pages.inventory.ledger.type.compensate' }) },
        ADJUSTMENT: { text: intl.formatMessage({ id: 'pages.inventory.ledger.type.adjustment' }) },
        INITIAL_LOAD: { text: intl.formatMessage({ id: 'pages.inventory.ledger.type.initialLoad' }) },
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
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.change' }),
      dataIndex: 'change_amount',
      valueType: 'digit',
      hideInSearch: true,
      width: 100,
      render: (_, record) => {
        const isPositive = record.change_amount > 0;
        return (
          <span style={{ color: isPositive ? 'green' : 'red' }}>
            {isPositive ? '+' : ''}
            {record.change_amount}
          </span>
        );
      },
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.before' }),
      dataIndex: 'before_quantity',
      valueType: 'digit',
      hideInSearch: true,
      width: 80,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.after' }),
      dataIndex: 'after_quantity',
      valueType: 'digit',
      hideInSearch: true,
      width: 80,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.operationId' }),
      dataIndex: 'operation_id',
      valueType: 'text',
      ellipsis: true,
      width: 200,
      copyable: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.ledger.column.reason' }),
      dataIndex: 'reason',
      valueType: 'text',
      hideInSearch: true,
      ellipsis: true,
      width: 150,
    },
  ];

  return (
    <PageContainer
      header={{
        title: intl.formatMessage({ id: 'pages.inventory.ledger.title' }),
        subTitle: intl.formatMessage({ id: 'pages.inventory.ledger.subTitle' }),
      }}
    >
      <ProTable<InventoryAPI.LedgerEntry, InventoryAPI.LedgerListParams>
        headerTitle={intl.formatMessage({ id: 'pages.inventory.ledger.headerTitle' })}
        actionRef={actionRef}
        rowKey="id"
        search={{ labelWidth: 120 }}
        toolBarRender={() => [
          <Button key="export" icon={<DownloadOutlined />} onClick={handleExport}>
            {intl.formatMessage({ id: 'pages.inventory.ledger.action.export' })}
          </Button>,
        ]}
        request={async (params) => {
          let operationType: string | undefined;
          if (params.operation_type) {
            if (Array.isArray(params.operation_type)) {
              operationType = params.operation_type.join(',');
            } else {
              operationType = params.operation_type;
            }
          }

          const queryParams: InventoryAPI.LedgerListParams = {
            sku_id: params.sku_id,
            operation_type: operationType,
            start_date: params.start_date,
            end_date: params.end_date,
            operation_id: params.operation_id,
            page: params.current || 1,
            per_page: params.pageSize || 20,
          };

          searchParamsRef.current = {
            sku_id: queryParams.sku_id,
            operation_type: queryParams.operation_type,
            start_date: queryParams.start_date,
            end_date: queryParams.end_date,
            operation_id: queryParams.operation_id,
          };

          const response = await getLedgerList(queryParams);
          return {
            data: response.entries,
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
    </PageContainer>
  );
};

export default LedgerList;
