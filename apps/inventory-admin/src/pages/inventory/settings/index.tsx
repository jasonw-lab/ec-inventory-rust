import { SettingOutlined } from '@ant-design/icons';
import { PageContainer, ProCard, ProForm, ProFormDigit } from '@ant-design/pro-components';
import { useIntl, useRequest } from '@umijs/max';
import { message, Spin, Typography } from 'antd';
import React from 'react';
import { getSettings, updateSettings } from '@/services/inventory/api';

const { Text } = Typography;

const SystemSettings: React.FC = () => {
  const intl = useIntl();

  // Fetch current settings
  const {
    data: settings,
    loading,
    refresh,
  } = useRequest<{ data: InventoryAPI.SettingsResponse }>(getSettings);

  // Handle form submit
  const handleSubmit = async (values: InventoryAPI.UpdateSettingsRequest) => {
    try {
      await updateSettings(values);
      message.success(
        intl.formatMessage({ id: 'pages.inventory.settings.updateSuccess' }),
      );
      refresh();
      return true;
    } catch (_error) {
      message.error(
        intl.formatMessage({ id: 'pages.inventory.settings.updateError' }),
      );
      return false;
    }
  };

  return (
    <PageContainer
      header={{
        title: intl.formatMessage({ id: 'pages.inventory.settings.title' }),
        subTitle: intl.formatMessage({ id: 'pages.inventory.settings.subTitle' }),
      }}
    >
      <ProCard
        title={
          <span>
            <SettingOutlined style={{ marginRight: 8 }} />
            {intl.formatMessage({ id: 'pages.inventory.settings.basicSettings' })}
          </span>
        }
        bordered
        headerBordered
      >
        {loading ? (
          <div style={{ textAlign: 'center', padding: 50 }}>
            <Spin />
          </div>
        ) : (
          <ProForm<InventoryAPI.UpdateSettingsRequest>
            layout="horizontal"
            labelCol={{ span: 8 }}
            wrapperCol={{ span: 8 }}
            onFinish={handleSubmit}
            initialValues={settings}
            submitter={{
              searchConfig: {
                submitText: intl.formatMessage({ id: 'pages.inventory.settings.save' }),
                resetText: intl.formatMessage({ id: 'pages.inventory.settings.reset' }),
              },
            }}
          >
            <ProFormDigit
              name="low_stock_threshold"
              label={intl.formatMessage({ id: 'pages.inventory.settings.lowStockThreshold' })}
              tooltip={intl.formatMessage({ id: 'pages.inventory.settings.lowStockThresholdTooltip' })}
              min={0}
              fieldProps={{ precision: 0 }}
              rules={[
                {
                  required: true,
                  message: intl.formatMessage({ id: 'pages.inventory.settings.lowStockThresholdRequired' }),
                },
              ]}
              extra={
                <Text type="secondary">
                  {intl.formatMessage({ id: 'pages.inventory.settings.lowStockThresholdExtra' })}
                </Text>
              }
            />
            <ProFormDigit
              name="idempotency_ttl_days"
              label={intl.formatMessage({ id: 'pages.inventory.settings.idempotencyTtlDays' })}
              tooltip={intl.formatMessage({ id: 'pages.inventory.settings.idempotencyTtlDaysTooltip' })}
              min={1}
              max={365}
              fieldProps={{ precision: 0 }}
              rules={[
                {
                  required: true,
                  message: intl.formatMessage({ id: 'pages.inventory.settings.idempotencyTtlDaysRequired' }),
                },
              ]}
              extra={
                <Text type="secondary">
                  {intl.formatMessage({ id: 'pages.inventory.settings.idempotencyTtlDaysExtra' })}
                </Text>
              }
            />
          </ProForm>
        )}
      </ProCard>
    </PageContainer>
  );
};

export default SystemSettings;
