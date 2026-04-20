import type { ActionType, ProColumns } from '@ant-design/pro-components';
import {
  PageContainer,
  ProCard,
  ProDescriptions,
  ProTable,
} from '@ant-design/pro-components';
import { useIntl, useRequest } from '@umijs/max';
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

const InventoryList: React.FC = () => {
  const { token } = useToken();
  const intl = useIntl();
  const actionRef = useRef<ActionType>();
  const [form] = Form.useForm();
  const [messageApi, contextHolder] = message.useMessage();

  const [drawerVisible, setDrawerVisible] = useState(false);
  const [selectedSkuId, setSelectedSkuId] = useState<number | null>(null);
  const [adjustModalVisible, setAdjustModalVisible] = useState(false);

  const statusMap: Record<string, { color: string; text: string; badge: 'error' | 'warning' | 'success' }> = {
    out_of_stock: { color: 'red', text: intl.formatMessage({ id: 'pages.inventory.list.status.outOfStock' }), badge: 'error' },
    low_stock: { color: 'orange', text: intl.formatMessage({ id: 'pages.inventory.list.status.lowStock' }), badge: 'warning' },
    normal: { color: 'green', text: intl.formatMessage({ id: 'pages.inventory.list.status.normal' }), badge: 'success' },
  };

  const {
    data: detail,
    loading: detailLoading,
    run: fetchDetail,
  } = useRequest(
    (skuId: number) => getInventoryDetail(skuId),
    { manual: true },
  ) as {
    data: InventoryAPI.InventoryDetail | undefined;
    loading: boolean;
    run: (skuId: number) => void;
  };

  const { run: runAdjustment, loading: adjustLoading } = useRequest(
    (skuId: number, data: InventoryAPI.AdjustmentRequest) =>
      createAdjustment(skuId, data),
    {
      manual: true,
      onSuccess: (result: unknown) => {
        const res = result as InventoryAPI.AdjustmentResponse;
        messageApi.success(
          intl.formatMessage(
            { id: 'pages.inventory.list.message.adjustmentSuccess' },
            { before: res.before_quantity, after: res.after_quantity },
          ),
        );
        setAdjustModalVisible(false);
        form.resetFields();
        if (selectedSkuId) fetchDetail(selectedSkuId);
        actionRef.current?.reload();
      },
      onError: (error: unknown) => {
        const err = error as { response?: { status?: number }; message?: string };
        if (err?.response?.status === 409) {
          messageApi.error(intl.formatMessage({ id: 'pages.inventory.list.message.concurrencyConflict' }));
          if (selectedSkuId) fetchDetail(selectedSkuId);
        } else {
          messageApi.error(err?.message || intl.formatMessage({ id: 'pages.inventory.list.message.adjustmentFailed' }));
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
    } catch {
      // Validation error
    }
  };

  const columns: ProColumns<InventoryAPI.InventoryListItem>[] = [
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.column.skuId' }),
      dataIndex: 'sku_id',
      valueType: 'text',
      render: (_, record) => (
        <a onClick={() => openDrawer(record.sku_id)}>{record.sku_id}</a>
      ),
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.column.quantity' }),
      dataIndex: 'quantity',
      valueType: 'digit',
      sorter: true,
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.column.status' }),
      dataIndex: 'status',
      valueType: 'select',
      valueEnum: {
        all: { text: intl.formatMessage({ id: 'pages.inventory.list.filter.all' }), status: 'Default' },
        out_of_stock: { text: intl.formatMessage({ id: 'pages.inventory.list.filter.outOfStock' }), status: 'Error' },
        low_stock: { text: intl.formatMessage({ id: 'pages.inventory.list.filter.lowStock' }), status: 'Warning' },
        normal: { text: intl.formatMessage({ id: 'pages.inventory.list.filter.normal' }), status: 'Success' },
      },
      render: (_, record) => {
        const statusInfo = statusMap[record.status] || { color: 'default', text: record.status, badge: 'success' as const };
        return <Badge status={statusInfo.badge} text={statusInfo.text} />;
      },
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.column.createdAt' }),
      dataIndex: 'created_at',
      valueType: 'dateTime',
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.column.lastUpdated' }),
      dataIndex: 'last_updated_at',
      valueType: 'dateTime',
      sorter: true,
      hideInSearch: true,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.column.actions' }),
      valueType: 'option',
      key: 'option',
      render: (_, record) => [
        <a key="detail" onClick={() => openDrawer(record.sku_id)}>
          {intl.formatMessage({ id: 'pages.inventory.list.action.detail' })}
        </a>,
      ],
    },
  ];

  const historyColumns = [
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.id' }),
      dataIndex: 'id',
      width: 60,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.operationId' }),
      dataIndex: 'operation_id',
      ellipsis: true,
      width: 150,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.type' }),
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
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.change' }),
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
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.before' }),
      dataIndex: 'before_quantity',
      width: 70,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.after' }),
      dataIndex: 'after_quantity',
      width: 70,
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.reason' }),
      dataIndex: 'reason',
      ellipsis: true,
      render: (reason: string | undefined) => reason || '-',
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.list.history.column.createdAt' }),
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
        title: intl.formatMessage({ id: 'pages.inventory.list.title' }),
        subTitle: intl.formatMessage({ id: 'pages.inventory.list.subTitle' }),
      }}
    >
      {contextHolder}

      <ProTable<InventoryAPI.InventoryListItem, InventoryAPI.InventoryListParams>
        headerTitle={intl.formatMessage({ id: 'pages.inventory.list.headerTitle' })}
        actionRef={actionRef}
        rowKey="sku_id"
        search={{ labelWidth: 120 }}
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

      <Drawer
        title={intl.formatMessage(
          { id: 'pages.inventory.list.detail.title' },
          { skuId: selectedSkuId },
        )}
        placement="right"
        width={720}
        onClose={closeDrawer}
        open={drawerVisible}
        extra={
          <Space>
            <Button onClick={() => selectedSkuId && fetchDetail(selectedSkuId)}>
              {intl.formatMessage({ id: 'pages.inventory.list.action.refresh' })}
            </Button>
            <Button
              type="primary"
              onClick={() => setAdjustModalVisible(true)}
              disabled={detailLoading}
            >
              {intl.formatMessage({ id: 'pages.inventory.list.action.adjust' })}
            </Button>
          </Space>
        }
      >
        <ProCard
          title={intl.formatMessage({ id: 'pages.inventory.list.detail.basicInformation' })}
          loading={detailLoading}
        >
          <ProDescriptions column={1}>
            <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.inventory.list.detail.skuId' })}>
              {detail?.sku_id}
            </ProDescriptions.Item>
            <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.inventory.list.detail.quantity' })}>
              <span style={{ fontSize: 18, fontWeight: 'bold' }}>{detail?.quantity}</span>
            </ProDescriptions.Item>
            <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.inventory.list.detail.status' })}>
              <Badge status={statusInfo.badge} text={statusInfo.text} />
            </ProDescriptions.Item>
            <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.inventory.list.detail.createdAt' })}>
              {detail?.created_at}
            </ProDescriptions.Item>
            <ProDescriptions.Item label={intl.formatMessage({ id: 'pages.inventory.list.detail.lastUpdated' })}>
              {detail?.last_updated_at}
            </ProDescriptions.Item>
          </ProDescriptions>
        </ProCard>

        <ProCard
          title={intl.formatMessage({ id: 'pages.inventory.list.detail.changeHistory' })}
          style={{ marginTop: 16 }}
        >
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
              pagination={{ showSizeChanger: true, defaultPageSize: 10, size: 'small' }}
              size="small"
            />
          )}
        </ProCard>
      </Drawer>

      <Modal
        title={intl.formatMessage({ id: 'pages.inventory.list.modal.adjustTitle' })}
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
            label={intl.formatMessage({ id: 'pages.inventory.list.modal.adjustmentType' })}
            rules={[{ required: true, message: intl.formatMessage({ id: 'pages.inventory.list.modal.selectAdjustmentType' }) }]}
            initialValue="increase"
          >
            <Radio.Group>
              <Radio.Button value="increase">
                {intl.formatMessage({ id: 'pages.inventory.list.modal.increase' })}
              </Radio.Button>
              <Radio.Button value="decrease">
                {intl.formatMessage({ id: 'pages.inventory.list.modal.decrease' })}
              </Radio.Button>
            </Radio.Group>
          </Form.Item>

          <Form.Item
            name="quantity"
            label={intl.formatMessage({ id: 'pages.inventory.list.modal.quantity' })}
            rules={[
              { required: true, message: intl.formatMessage({ id: 'pages.inventory.list.modal.enterQuantity' }) },
              { type: 'number', min: 1, message: intl.formatMessage({ id: 'pages.inventory.list.modal.quantityMin' }) },
            ]}
          >
            <InputNumber
              style={{ width: '100%' }}
              min={1}
              placeholder={intl.formatMessage({ id: 'pages.inventory.list.modal.quantityPlaceholder' })}
            />
          </Form.Item>

          <Form.Item
            name="reason"
            label={intl.formatMessage({ id: 'pages.inventory.list.modal.reason' })}
            rules={[
              { required: true, message: intl.formatMessage({ id: 'pages.inventory.list.modal.enterReason' }) },
              { max: 500, message: intl.formatMessage({ id: 'pages.inventory.list.modal.reasonMax' }) },
            ]}
          >
            <TextArea
              rows={3}
              placeholder={intl.formatMessage({ id: 'pages.inventory.list.modal.reasonPlaceholder' })}
              showCount
              maxLength={500}
            />
          </Form.Item>
        </Form>

        <Alert
          message={intl.formatMessage({ id: 'pages.inventory.list.modal.noteTitle' })}
          description={
            <span>
              {intl.formatMessage({ id: 'pages.inventory.list.column.quantity' })}: <strong>{detail?.quantity}</strong>
              <br />
              {intl.formatMessage({ id: 'pages.inventory.list.detail.lastUpdated' })}: {detail?.last_updated_at}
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
