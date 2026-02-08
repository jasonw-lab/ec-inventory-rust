import {
  PageContainer,
  ProCard,
  ProDescriptions,
  ProTable,
} from '@ant-design/pro-components';
import { history, useParams, useRequest } from '@umijs/max';
import {
  Alert,
  Badge,
  Button,
  Form,
  InputNumber,
  message,
  Modal,
  Radio,
  Space,
  Tag,
  Input,
} from 'antd';
import React, { useState } from 'react';
import {
  createAdjustment,
  getInventoryDetail,
  getInventoryHistory,
} from '@/services/inventory/api';

const { TextArea } = Input;

const statusMap: Record<string, { color: string; text: string; badge: 'error' | 'warning' | 'success' }> = {
  out_of_stock: { color: 'red', text: 'Out of Stock', badge: 'error' },
  low_stock: { color: 'orange', text: 'Low Stock', badge: 'warning' },
  normal: { color: 'green', text: 'Normal', badge: 'success' },
};

const InventoryDetail: React.FC = () => {
  const { skuId } = useParams<{ skuId: string }>();
  const [form] = Form.useForm();
  const [adjustModalVisible, setAdjustModalVisible] = useState(false);
  const [messageApi, contextHolder] = message.useMessage();

  // Fetch inventory detail
  const {
    data: detail,
    loading: detailLoading,
    refresh: refreshDetail,
    error: detailError,
  } = useRequest(() => getInventoryDetail(Number(skuId)), {
    refreshDeps: [skuId],
  });

  // Adjustment mutation
  const { run: runAdjustment, loading: adjustLoading } = useRequest(
    (data: InventoryAPI.AdjustmentRequest) =>
      createAdjustment(Number(skuId), data),
    {
      manual: true,
      onSuccess: (result) => {
        messageApi.success(
          `Adjustment successful: ${result.before_quantity} -> ${result.after_quantity}`,
        );
        setAdjustModalVisible(false);
        form.resetFields();
        refreshDetail();
      },
      onError: (error: any) => {
        if (error?.response?.status === 409) {
          messageApi.error(
            'Concurrency conflict: The inventory has been modified. Please refresh and try again.',
          );
          refreshDetail();
        } else {
          messageApi.error(error?.message || 'Adjustment failed');
        }
      },
    },
  );

  const handleAdjust = async () => {
    try {
      const values = await form.validateFields();
      if (!detail) return;

      await runAdjustment({
        adjustment_type: values.adjustment_type,
        quantity: values.quantity,
        reason: values.reason,
        last_updated_at: detail.last_updated_at,
      });
    } catch (error) {
      // Validation error
    }
  };

  const historyColumns = [
    {
      title: 'ID',
      dataIndex: 'id',
      width: 80,
    },
    {
      title: 'Operation ID',
      dataIndex: 'operation_id',
      ellipsis: true,
    },
    {
      title: 'Type',
      dataIndex: 'operation_type',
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
      render: (amount: number) => (
        <span style={{ color: amount >= 0 ? 'green' : 'red' }}>
          {amount >= 0 ? '+' : ''}
          {amount}
        </span>
      ),
    },
    {
      title: 'Before',
      dataIndex: 'before_quantity',
    },
    {
      title: 'After',
      dataIndex: 'after_quantity',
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
    },
  ];

  if (detailError) {
    return (
      <PageContainer>
        <Alert
          message="Error"
          description={`Failed to load inventory detail for SKU ${skuId}`}
          type="error"
          showIcon
          action={
            <Button onClick={() => history.push('/inventory/list')}>
              Back to List
            </Button>
          }
        />
      </PageContainer>
    );
  }

  const statusInfo = statusMap[detail?.status || ''] || {
    color: 'default',
    text: detail?.status || '',
    badge: 'default' as const,
  };

  return (
    <PageContainer
      header={{
        title: `Inventory Detail - SKU ${skuId}`,
        onBack: () => history.push('/inventory/list'),
      }}
    >
      {contextHolder}

      <ProCard title="Basic Information" loading={detailLoading}>
        <ProDescriptions column={2}>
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

        <div style={{ marginTop: 16 }}>
          <Button
            type="primary"
            onClick={() => setAdjustModalVisible(true)}
            disabled={detailLoading}
          >
            Adjust Inventory
          </Button>
        </div>
      </ProCard>

      <ProCard title="Change History" style={{ marginTop: 16 }}>
        <ProTable<InventoryAPI.HistoryEntry>
          search={false}
          options={false}
          rowKey="id"
          columns={historyColumns as any}
          request={async (params) => {
            const response = await getInventoryHistory(Number(skuId), {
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
          }}
        />
      </ProCard>

      <Modal
        title="Adjust Inventory"
        open={adjustModalVisible}
        onCancel={() => {
          setAdjustModalVisible(false);
          form.resetFields();
        }}
        onOk={handleAdjust}
        confirmLoading={adjustLoading}
        destroyOnClose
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

export default InventoryDetail;
