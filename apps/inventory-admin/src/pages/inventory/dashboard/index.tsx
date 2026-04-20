import {
  AlertOutlined,
  DatabaseOutlined,
  ExclamationCircleOutlined,
  ReloadOutlined,
  WarningOutlined,
} from '@ant-design/icons';
import { PageContainer, StatisticCard } from '@ant-design/pro-components';
import { Area } from '@ant-design/plots';
import { history, useIntl, useRequest } from '@umijs/max';
import { Badge, Button, Card, Col, Row, Table, theme, Tooltip, Typography } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import dayjs from 'dayjs';
import React, { useCallback, useState } from 'react';
import {
  getDashboardAlerts,
  getDashboardChartData,
  getDashboardSummary,
} from '@/services/inventory/api';

const { Text } = Typography;
const { useToken } = theme;

const InventoryDashboard: React.FC = () => {
  const { token } = useToken();
  const intl = useIntl();
  const [autoRefresh, setAutoRefresh] = useState(true);

  const {
    data: summary,
    loading: summaryLoading,
    refresh: refreshSummary,
  } = useRequest<{ data: InventoryAPI.DashboardSummary }>(getDashboardSummary, {
    pollingInterval: autoRefresh ? 60000 : 0,
  });

  const {
    data: alerts,
    loading: alertsLoading,
    refresh: refreshAlerts,
  } = useRequest<{ data: InventoryAPI.DashboardAlerts }>(getDashboardAlerts, {
    pollingInterval: autoRefresh ? 60000 : 0,
  });

  const {
    data: chartData,
    loading: chartLoading,
    refresh: refreshChart,
  } = useRequest<{ data: InventoryAPI.DashboardChartData }>(getDashboardChartData, {
    pollingInterval: autoRefresh ? 60000 : 0,
  });

  const handleRefresh = useCallback(() => {
    refreshSummary();
    refreshAlerts();
    refreshChart();
  }, [refreshSummary, refreshAlerts, refreshChart]);

  const alertColumns: ColumnsType<InventoryAPI.AlertItem> = [
    {
      title: intl.formatMessage({ id: 'pages.inventory.dashboard.columnSkuId' }),
      dataIndex: 'sku_id',
      key: 'sku_id',
      render: (skuId: number) => (
        <a onClick={() => history.push(`/inventory/list?sku_id=${skuId}`)}>{skuId}</a>
      ),
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.dashboard.columnQuantity' }),
      dataIndex: 'quantity',
      key: 'quantity',
      render: (quantity: number) => (
        <Text type={quantity === 0 ? 'danger' : 'warning'}>{quantity}</Text>
      ),
    },
    {
      title: intl.formatMessage({ id: 'pages.inventory.dashboard.columnLastUpdated' }),
      dataIndex: 'last_updated_at',
      key: 'last_updated_at',
      render: (date: string) => dayjs(date).format('YYYY-MM-DD HH:mm:ss'),
    },
  ];

  const decreaseLabel = intl.formatMessage({ id: 'pages.inventory.dashboard.chartSeriesDecrease' });
  const compensateLabel = intl.formatMessage({ id: 'pages.inventory.dashboard.chartSeriesCompensate' });

  const transformedChartData = React.useMemo(() => {
    if (!chartData?.data) return [];
    const result: { hour: string; type: string; count: number }[] = [];
    chartData.data.forEach((point: InventoryAPI.ChartDataPoint) => {
      const hourLabel = dayjs(point.hour).format('HH:00');
      result.push({ hour: hourLabel, type: decreaseLabel, count: point.decrease_count });
      result.push({ hour: hourLabel, type: compensateLabel, count: point.compensate_count });
    });
    return result;
  }, [chartData, decreaseLabel, compensateLabel]);

  const chartConfig = {
    data: transformedChartData,
    xField: 'hour',
    yField: 'count',
    seriesField: 'type',
    smooth: true,
    areaStyle: { fillOpacity: 0.6 },
    legend: { position: 'top' as const },
    xAxis: { title: { text: intl.formatMessage({ id: 'pages.inventory.dashboard.chartXAxis' }) } },
    yAxis: { title: { text: intl.formatMessage({ id: 'pages.inventory.dashboard.chartYAxis' }) } },
  };

  const normalStockCount = summary
    ? summary.total_skus - summary.out_of_stock_count - summary.low_stock_count
    : 0;

  return (
    <PageContainer
      header={{
        title: intl.formatMessage({ id: 'pages.inventory.dashboard.title' }),
        subTitle: intl.formatMessage({ id: 'pages.inventory.dashboard.subTitle' }),
        extra: [
          <Tooltip
            key="auto-refresh"
            title={intl.formatMessage({
              id: autoRefresh
                ? 'pages.inventory.dashboard.autoRefreshOn'
                : 'pages.inventory.dashboard.autoRefreshOff',
            })}
          >
            <Button
              type={autoRefresh ? 'primary' : 'default'}
              icon={<ReloadOutlined spin={autoRefresh} />}
              onClick={() => setAutoRefresh(!autoRefresh)}
            >
              {intl.formatMessage({
                id: autoRefresh
                  ? 'pages.inventory.dashboard.autoRefreshAuto'
                  : 'pages.inventory.dashboard.autoRefreshManual',
              })}
            </Button>
          </Tooltip>,
          <Button key="refresh" icon={<ReloadOutlined />} onClick={handleRefresh}>
            {intl.formatMessage({ id: 'pages.inventory.dashboard.refresh' })}
          </Button>,
        ],
      }}
    >
      {/* Summary Cards */}
      <Row gutter={[16, 16]}>
        <Col xs={24} sm={12} lg={6}>
          <StatisticCard
            statistic={{
              title: intl.formatMessage({ id: 'pages.inventory.dashboard.totalSkus' }),
              value: summary?.total_skus ?? '-',
              icon: <DatabaseOutlined style={{ fontSize: 24, color: token.colorPrimary }} />,
            }}
            loading={summaryLoading}
          />
        </Col>
        <Col xs={24} sm={12} lg={6}>
          <StatisticCard
            statistic={{
              title: intl.formatMessage({ id: 'pages.inventory.dashboard.outOfStock' }),
              value: summary?.out_of_stock_count ?? '-',
              icon: <ExclamationCircleOutlined style={{ fontSize: 24, color: token.colorError }} />,
              valueStyle: { color: token.colorError },
            }}
            loading={summaryLoading}
          />
        </Col>
        <Col xs={24} sm={12} lg={6}>
          <StatisticCard
            statistic={{
              title: intl.formatMessage({ id: 'pages.inventory.dashboard.lowStock' }),
              value: summary?.low_stock_count ?? '-',
              description: (
                <span>
                  {intl.formatMessage(
                    { id: 'pages.inventory.dashboard.lowStockThreshold' },
                    { threshold: summary?.low_stock_threshold ?? 10 },
                  )}
                </span>
              ),
              icon: <WarningOutlined style={{ fontSize: 24, color: token.colorWarning }} />,
              valueStyle: { color: token.colorWarning },
            }}
            loading={summaryLoading}
          />
        </Col>
        <Col xs={24} sm={12} lg={6}>
          <StatisticCard
            statistic={{
              title: intl.formatMessage({ id: 'pages.inventory.dashboard.normalStock' }),
              value: normalStockCount,
              icon: <DatabaseOutlined style={{ fontSize: 24, color: token.colorSuccess }} />,
              valueStyle: { color: token.colorSuccess },
            }}
            loading={summaryLoading}
          />
        </Col>
      </Row>

      {/* Chart */}
      <Row gutter={[16, 16]} style={{ marginTop: 16 }}>
        <Col span={24}>
          <Card
            title={intl.formatMessage({ id: 'pages.inventory.dashboard.chartTitle' })}
            loading={chartLoading}
          >
            {transformedChartData.length > 0 ? (
              <Area {...chartConfig} height={300} />
            ) : (
              <Text type="secondary" style={{ display: 'block', textAlign: 'center', padding: 50 }}>
                {intl.formatMessage({ id: 'pages.inventory.dashboard.noChartData' })}
              </Text>
            )}
          </Card>
        </Col>
      </Row>

      {/* Alerts */}
      <Row gutter={[16, 16]} style={{ marginTop: 16 }}>
        <Col xs={24} lg={12}>
          <Card
            title={
              <span>
                <Badge status="error" />
                {intl.formatMessage({ id: 'pages.inventory.dashboard.outOfStockAlerts' })}
                {` (${alerts?.out_of_stock?.length ?? 0})`}
              </span>
            }
            loading={alertsLoading}
            extra={
              <Button
                type="link"
                size="small"
                onClick={() => history.push('/inventory/list?status=out_of_stock')}
              >
                {intl.formatMessage({ id: 'pages.inventory.dashboard.viewAll' })}
              </Button>
            }
          >
            <Table
              columns={alertColumns}
              dataSource={alerts?.out_of_stock?.slice(0, 5) ?? []}
              rowKey="sku_id"
              pagination={false}
              size="small"
              locale={{
                emptyText: intl.formatMessage({ id: 'pages.inventory.dashboard.noOutOfStock' }),
              }}
            />
          </Card>
        </Col>
        <Col xs={24} lg={12}>
          <Card
            title={
              <span>
                <Badge status="warning" />
                {intl.formatMessage({ id: 'pages.inventory.dashboard.lowStockWarnings' })}
                {` (${alerts?.low_stock?.length ?? 0})`}
              </span>
            }
            loading={alertsLoading}
            extra={
              <Button
                type="link"
                size="small"
                onClick={() => history.push('/inventory/list?status=low_stock')}
              >
                {intl.formatMessage({ id: 'pages.inventory.dashboard.viewAll' })}
              </Button>
            }
          >
            <Table
              columns={alertColumns}
              dataSource={alerts?.low_stock?.slice(0, 5) ?? []}
              rowKey="sku_id"
              pagination={false}
              size="small"
              locale={{
                emptyText: intl.formatMessage({ id: 'pages.inventory.dashboard.noLowStock' }),
              }}
            />
          </Card>
        </Col>
      </Row>

      {/* Error Count */}
      {alerts && alerts.error_count > 0 && (
        <Row gutter={[16, 16]} style={{ marginTop: 16 }}>
          <Col span={24}>
            <Card>
              <StatisticCard
                statistic={{
                  title: intl.formatMessage({ id: 'pages.inventory.dashboard.failedOperations' }),
                  value: alerts.error_count,
                  icon: <AlertOutlined style={{ fontSize: 24, color: token.colorError }} />,
                  valueStyle: { color: token.colorError },
                }}
              />
            </Card>
          </Col>
        </Row>
      )}
    </PageContainer>
  );
};

export default InventoryDashboard;
