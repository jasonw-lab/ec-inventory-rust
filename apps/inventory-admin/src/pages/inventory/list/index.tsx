import type { ActionType, ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProTable } from '@ant-design/pro-components';
import { history, useIntl } from '@umijs/max';
import { Badge, Button, Tag } from 'antd';
import React, { useRef } from 'react';
import { getInventoryList } from '@/services/inventory/api';

const statusMap: Record<string, { color: string; text: string }> = {
  out_of_stock: { color: 'red', text: 'Out of Stock' },
  low_stock: { color: 'orange', text: 'Low Stock' },
  normal: { color: 'green', text: 'Normal' },
};

const InventoryList: React.FC = () => {
  const actionRef = useRef<ActionType>();
  const intl = useIntl();

  const columns: ProColumns<InventoryAPI.InventoryListItem>[] = [
    {
      title: 'SKU ID',
      dataIndex: 'sku_id',
      valueType: 'text',
      render: (_, record) => (
        <a onClick={() => history.push(`/inventory/detail/${record.sku_id}`)}>
          {record.sku_id}
        </a>
      ),
    },
    {
      title: 'Quantity',
      dataIndex: 'quantity',
      valueType: 'digit',
      sorter: true,
      hideInSearch: true,
    },
    {
      title: 'Status',
      dataIndex: 'status',
      valueType: 'select',
      valueEnum: {
        all: { text: 'All', status: 'Default' },
        out_of_stock: { text: 'Out of Stock', status: 'Error' },
        low_stock: { text: 'Low Stock', status: 'Warning' },
        normal: { text: 'Normal', status: 'Success' },
      },
      render: (_, record) => {
        const statusInfo = statusMap[record.status] || { color: 'default', text: record.status };
        return <Badge status={record.status === 'out_of_stock' ? 'error' : record.status === 'low_stock' ? 'warning' : 'success'} text={statusInfo.text} />;
      },
    },
    {
      title: 'Created At',
      dataIndex: 'created_at',
      valueType: 'dateTime',
      hideInSearch: true,
    },
    {
      title: 'Last Updated',
      dataIndex: 'last_updated_at',
      valueType: 'dateTime',
      sorter: true,
      hideInSearch: true,
    },
    {
      title: 'Actions',
      valueType: 'option',
      key: 'option',
      render: (_, record) => [
        <a
          key="detail"
          onClick={() => history.push(`/inventory/detail/${record.sku_id}`)}
        >
          Detail
        </a>,
      ],
    },
  ];

  return (
    <PageContainer
      header={{
        title: 'Inventory List',
        subTitle: 'Manage inventory items',
      }}
    >
      <ProTable<InventoryAPI.InventoryListItem, InventoryAPI.InventoryListParams>
        headerTitle="Inventory Items"
        actionRef={actionRef}
        rowKey="sku_id"
        search={{
          labelWidth: 120,
        }}
        request={async (params, sort) => {
          // Map sort to API format
          let sortParam: string | undefined;
          if (sort?.quantity) {
            sortParam = 'quantity_asc';
          } else if (sort?.last_updated_at) {
            sortParam = 'updated_desc';
          } else {
            sortParam = 'sku_asc';
          }

          const response = await getInventoryList({
            sku_id: params.sku_id,
            status: params.status === 'all' ? undefined : params.status,
            sort: sortParam as InventoryAPI.InventoryListParams['sort'],
            page: params.current || 1,
            per_page: params.pageSize || 20,
          });

          return {
            data: response.items,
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

export default InventoryList;
