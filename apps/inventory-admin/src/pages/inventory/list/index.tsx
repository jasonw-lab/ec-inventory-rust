import type { ActionType, ProColumns } from '@ant-design/pro-components';
import {
  PageContainer,
  ProCard,
  ProDescriptions,
  ProTable,
} from '@ant-design/pro-components';
import { useRequest } from '@umijs/max';
import {
  Alert,
  Badge,
  Button,
  Drawer,
  Form,
  Input,
  InputNumber,
  message,
  Modal,
  Radio,
  Space,
  Tag,
  theme,
  Typography,
} from 'antd';
import React, { useRef, useState } from 'react';

const { Text } = Typography;
const { useToken } = theme;
import {
  createAdjustment,
  getInventoryDetail,
  getInventoryHistory,
  getInventoryList,
} from '@/services/inventory/api';

const { TextArea } = Input;

const statusMap: Record<string, { color: string; text: string; badge: 'error' | 'warning' | 'success' }> = {
  out_of_stock: { color: 'red', text: 'Out of Stock', badge: 'error' },
  low_stock: { color: 'orange', text: 'Low Stock', badge: 'warning' },
  normal: { color: 'green', text: 'Normal', badge: 'success' },
};

const InventoryList: React.FC = () => {
  const { token } = useToken();
  const actionRef = useRef<ActionType>();
  const [form] = Form.useForm();
  const [messageApi, contextHolder] = message.useMessage();

  // Drawer state
  const [drawerVisible, setDrawerVisible] = useState(false);
  const [selectedSkuId, setSelectedSkuId] = useState<number | null>(null);
  const [adjustModalVisible, setAdjustModalVisible] = useState(false);

  // Fetch inventory detail
  const {
    data: detail,
    loading: detailLoading,
    run: fetchDetail,
  } = useRequest(
    (skuId: number) => getInventoryDetail(skuId),
    {
      manual: true,
    }
  ) as {
    data: InventoryAPI.InventoryDetail | undefined;
    loading: boolean;
    run: (skuId: number) => void;
  };

  // Adjustment mutation
  const { run: runAdjustment, loading: adjustLoading } = useRequest(
    (skuId: number, data: InventoryAPI.AdjustmentRequest) =>
      createAdjustment(skuId, data),
    {
      manual: true,
      onSuccess: (result: unknown) => {
        const res = result as InventoryAPI.AdjustmentResponse;
        messageApi.success(
          `Adjustment successful: ${res.before_quantity} -> ${res.after_quantity}`,
        );
        setAdjustModalVisible(false);
        form.resetFields();
        if (selectedSkuId) {
          fetchDetail(selectedSkuId);
        }
        actionRef.current?.reload();
      },
      onError: (error: unknown) => {
        const err = error as { response?: { status?: number }; message?: string };
        if (err?.response?.status === 409) {
          messageApi.error(
            'Concurrency conflict: The inventory has been modified. Please refresh and try again.',
          );
          if (selectedSkuId) {
            fetchDetail(selectedSkuId);
          }
        } else {
          messageApi.error(err?.message || 'Adjustment failed');
        }
      },
    },
  ) as {
    run: (skuId: number, data: InventoryAPI.AdjustmentRequest) => void;
    loading: boolean;
  };

  const openDrawer = (skuId: number) => {
    setSelectedSkuId(skuId);
    setDrawerVisible(true);
    fetchDetail(skuId);
  };

  const closeDrawer = () => {
    setDrawerVisible(false);
    setSelectedSkuId(null);
  };

  const handleAdjust = async () => {
    try {
      const values = await form.validateFields();
      if (!detail || !selectedSkuId) return;

      await runAdjustment(selectedSkuId, {
        adjustment_type: values.adjustment_type,
        quantity: values.quantity,
        reason: values.reason,
        last_updated_at: detail.last_updated_at,
      });
    } catch (error) {
      // Validation error
    }
  };

  const columns: ProColumns<InventoryAPI.InventoryListItem>[] = [
    {
      title: 'SKU ID',
      dataIndex: 'sku_id',
      valueType: 'text',
      render: (_, record) => (
        <a onClick={() => openDrawer(record.sku_id)}>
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
        const statusInfo = statusMap[record.status] || { color: 'default', text: record.status, badge: 'success' as const };
        return <Badge status={statusInfo.badge} text={statusInfo.text} />;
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
        <a key="detail" onClick={() => openDrawer(record.sku_id)}>
          Detail
        </a>,
      ],
    },
  ];

  const historyColumns = [
    {
      title: 'ID',
      dataIndex: 'id',
      width: 60,
    },
    {
      title: 'Operation ID',
      dataIndex: 'operation_id',
      ellipsis: true,
      width: 150,
    },
    {
      title: 'Type',
      dataIndex: 'operation_type',
      width: 100,
      render: (type: string) => {
        const colorMap: Record<string, string> = {
          DECREASE: 'red',
          COMPENSATE: 'green',
          ADJUSTMENT: 'blue',
          INITIAL_LOAD: 'purple',
        };
        return <Tag color={colorMap[type] || 'default'}>{type}</Tag>;
      },
    },
    {
      title: 'Change',
      dataIndex: 'change_amount',
      width: 80,
      render: (amount: number) => (
        <Text type={amount >= 0 ? 'success' : 'danger'}>
          {amount >= 0 ? '+' : ''}
          {amount}
        </Text>
      ),
    },
    {
      title: 'Before',
      dataIndex: 'before_quantity',
      width: 70,
    },
    {
      title: 'After',
      dataIndex: 'after_quantity',
      width: 70,
    },
    {
      title: 'Reason',
      dataIndex: 'reason',
      ellipsis: true,
      render: (reason: string | undefined) => reason || '-',
    },
    {
      title: 'Created At',
      dataIndex: 'created_at',
      valueType: 'dateTime',
      width: 150,
    },
  ];

  const statusInfo = statusMap[detail?.status || ''] || {
    color: 'default',
    text: detail?.status || '',
    badge: 'success' as const,
  };

  return (
    <PageContainer
      header={{
        title: 'Inventory List',
        subTitle: 'Manage inventory items',
      }}
    >
      {contextHolder}

      <ProTable<InventoryAPI.InventoryListItem, InventoryAPI.InventoryListParams>
        headerTitle="Inventory Items"
        actionRef={actionRef}
        rowKey="sku_id"
        search={{
          labelWidth: 120,
        }}
        request={async (params, sort) => {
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

      {/* Detail Drawer */}
      <Drawer
        title={`Inventory Detail - SKU ${selectedSkuId}`}
        placement="right"
        width={720}
        onClose={closeDrawer}
        open={drawerVisible}
        extra={
          <Space>
            <Button onClick={() => selectedSkuId && fetchDetail(selectedSkuId)}>
              Refresh
            </Button>
            <Button
              type="primary"
              onClick={() => setAdjustModalVisible(true)}
              disabled={detailLoading}
            >
              Adjust
            </Button>
          </Space>
        }
      >
        <ProCard title="Basic Information" loading={detailLoading}>
          <ProDescriptions column={1}>
            <ProDescriptions.Item label="SKU ID">
              {detail?.sku_id}
            </ProDescriptions.Item>
            <ProDescriptions.Item label="Quantity">
              <span style={{ fontSize: 18, fontWeight: 'bold' }}>
                {detail?.quantity}
              </span>
            </ProDescriptions.Item>
            <ProDescriptions.Item label="Status">
              <Badge status={statusInfo.badge} text={statusInfo.text} />
            </ProDescriptions.Item>
            <ProDescriptions.Item label="Created At">
              {detail?.created_at}
            </ProDescriptions.Item>
            <ProDescriptions.Item label="Last Updated">
              {detail?.last_updated_at}
            </ProDescriptions.Item>
          </ProDescriptions>
        </ProCard>

        <ProCard title="Change History" style={{ marginTop: 16 }}>
          {selectedSkuId && (
            <ProTable<InventoryAPI.HistoryEntry>
              search={false}
              options={false}
              rowKey="id"
              columns={historyColumns as any}
              request={async (params) => {
                const response = await getInventoryHistory(selectedSkuId, {
                  page: params.current || 1,
                  per_page: params.pageSize || 10,
                });
                return {
                  data: response.entries,
                  success: true,
                  total: response.pagination.total_items,
                };
              }}
              pagination={{
                showSizeChanger: true,
                defaultPageSize: 10,
                size: 'small',
              }}
              size="small"
            />
          )}
        </ProCard>
      </Drawer>

      {/* Adjustment Modal */}
      <Modal
        title="Adjust Inventory"
        open={adjustModalVisible}
        onCancel={() => {
          setAdjustModalVisible(false);
          form.resetFields();
        }}
        onOk={handleAdjust}
        confirmLoading={adjustLoading}
        destroyOnHidden
      >
        <Form form={form} layout="vertical">
          <Form.Item
            name="adjustment_type"
            label="Adjustment Type"
            rules={[{ required: true, message: 'Please select adjustment type' }]}
            initialValue="increase"
          >
            <Radio.Group>
              <Radio.Button value="increase">Increase</Radio.Button>
              <Radio.Button value="decrease">Decrease</Radio.Button>
            </Radio.Group>
          </Form.Item>

          <Form.Item
            name="quantity"
            label="Quantity"
            rules={[
              { required: true, message: 'Please enter quantity' },
              { type: 'number', min: 1, message: 'Quantity must be at least 1' },
            ]}
          >
            <InputNumber
              style={{ width: '100%' }}
              min={1}
              placeholder="Enter adjustment quantity"
            />
          </Form.Item>

          <Form.Item
            name="reason"
            label="Reason"
            rules={[
              { required: true, message: 'Please enter reason' },
              { max: 500, message: 'Reason cannot exceed 500 characters' },
            ]}
          >
            <TextArea
              rows={3}
              placeholder="Enter reason for adjustment"
              showCount
              maxLength={500}
            />
          </Form.Item>
        </Form>

        <Alert
          message="Note"
          description={
            <span>
              Current quantity: <strong>{detail?.quantity}</strong>
              <br />
              Last updated: {detail?.last_updated_at}
            </span>
          }
          type="info"
          showIcon
          style={{ marginTop: 16 }}
        />
      </Modal>
    </PageContainer>
  );
};

export default InventoryList;
