import type { ProColumns } from '@ant-design/pro-components';
import { PageContainer, ProCard, ProTable } from '@ant-design/pro-components';
import { history } from '@umijs/max';
import {
  Badge,
  Button,
  message,
  Progress,
  Radio,
  Space,
  Tag,
  Typography,
  Upload,
} from 'antd';
import type { UploadFile } from 'antd/es/upload/interface';
import { DownloadOutlined, InboxOutlined } from '@ant-design/icons';
import React, { useState } from 'react';
import { executeImport, previewImport } from '@/services/inventory/api';

const { Dragger } = Upload;
const { Text, Paragraph } = Typography;

const ImportPage: React.FC = () => {
  const [messageApi, contextHolder] = message.useMessage();
  const [file, setFile] = useState<File | null>(null);
  const [fileList, setFileList] = useState<UploadFile[]>([]);
  const [importType, setImportType] = useState<InventoryAPI.ImportType>('new_only');
  const [previewData, setPreviewData] = useState<InventoryAPI.ImportPreviewResponse | null>(null);
  const [previewLoading, setPreviewLoading] = useState(false);
  const [executing, setExecuting] = useState(false);
  const [progress, setProgress] = useState(0);

  const handleFileChange = async (info: { fileList: UploadFile[] }) => {
    const newFileList = info.fileList.slice(-1);
    setFileList(newFileList);

    if (newFileList.length === 0) {
      setFile(null);
      setPreviewData(null);
      return;
    }

    const uploadFile = newFileList[0];
    if (uploadFile.originFileObj) {
      setFile(uploadFile.originFileObj);
      await fetchPreview(uploadFile.originFileObj, importType);
    }
  };

  const fetchPreview = async (csvFile: File, type: InventoryAPI.ImportType) => {
    setPreviewLoading(true);
    try {
      const response = await previewImport(csvFile, type);

      if (!response || !response.rows || !response.stats) {
        throw new Error('Invalid response from server');
      }

      setPreviewData(response);
    } catch (error: unknown) {
      const err = error as { message?: string };
      messageApi.error(err?.message || 'Failed to preview import');
      setPreviewData(null);
    } finally {
      setPreviewLoading(false);
    }
  };

  const handleImportTypeChange = async (type: InventoryAPI.ImportType) => {
    setImportType(type);
    if (file) {
      await fetchPreview(file, type);
    }
  };

  const handleCancel = () => {
    setFile(null);
    setFileList([]);
    setPreviewData(null);
  };

  const handleExecute = async () => {
    if (!previewData) return;

    if (previewData.stats.valid === 0) {
      messageApi.error('No valid rows to import');
      return;
    }

    // Filter valid rows only
    const validRows: InventoryAPI.ImportRow[] = previewData.rows
      .filter((row) => row.action !== 'error')
      .map((row) => ({
        sku_id: row.sku_id,
        quantity: row.quantity,
      }));

    if (validRows.length === 0) {
      messageApi.error('No valid rows to import');
      return;
    }

    setExecuting(true);
    setProgress(0);

    const progressInterval = setInterval(() => {
      setProgress((prev) => Math.min(prev + 10, 90));
    }, 200);

    try {
      const response = await executeImport(importType, validRows);
      clearInterval(progressInterval);
      setProgress(100);

      if (response.failed > 0) {
        messageApi.warning(
          `${response.processed} items imported, ${response.failed} errors`,
        );
      } else {
        messageApi.success(`${response.processed} items imported successfully`);
      }

      setTimeout(() => {
        history.push('/inventory/list');
      }, 1500);
    } catch (error: unknown) {
      clearInterval(progressInterval);
      const err = error as { message?: string };
      messageApi.error(err?.message || 'Import failed');
      setProgress(0);
    } finally {
      setExecuting(false);
    }
  };

  const handleDownloadTemplate = () => {
    const csvContent = 'sku_id,available_qty\n10001,100\n10002,50\n10003,200';
    const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = 'import_template.csv';
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  };

  const getActionTag = (action: string) => {
    const actionMap: Record<string, { color: string; text: string }> = {
      new: { color: 'green', text: 'New' },
      update: { color: 'blue', text: 'Update' },
      error: { color: 'red', text: 'Error' },
    };
    const info = actionMap[action] || { color: 'default', text: action };
    return <Tag color={info.color}>{info.text}</Tag>;
  };

  const getStatusBadge = (action: string, error: string | null) => {
    if (action === 'error') {
      return <Badge status="error" text={error || 'Error'} />;
    }
    return <Badge status="success" text="Valid" />;
  };

  const previewColumns: ProColumns<InventoryAPI.ImportPreviewRow>[] = [
    {
      title: 'Row',
      dataIndex: 'row_number',
      width: 60,
    },
    {
      title: 'SKU ID',
      dataIndex: 'sku_id',
      width: 100,
      render: (_, record) => record.sku_id || '-',
    },
    {
      title: 'Quantity',
      dataIndex: 'quantity',
      width: 80,
    },
    {
      title: 'Current',
      dataIndex: 'current_quantity',
      width: 80,
      render: (_, record) => record.current_quantity ?? '-',
    },
    {
      title: 'Action',
      dataIndex: 'action',
      width: 100,
      render: (_, record) => getActionTag(record.action),
    },
    {
      title: 'Status',
      dataIndex: 'error',
      render: (_, record) => getStatusBadge(record.action, record.error),
    },
  ];

  const importTypeOptions = [
    {
      value: 'new_only',
      label: 'New only (Skip existing SKUs)',
    },
    {
      value: 'overwrite',
      label: 'Overwrite (Replace existing quantities)',
    },
    {
      value: 'adjust',
      label: 'Adjust (Add/subtract from existing)',
    },
  ];

  return (
    <PageContainer
      header={{
        title: 'Data Import',
        subTitle: 'Import inventory data from CSV',
      }}
    >
      {contextHolder}

      <ProCard title="CSV File Upload" style={{ marginBottom: 16 }}>
        <Dragger
          name="file"
          accept=".csv"
          fileList={fileList}
          onChange={handleFileChange}
          beforeUpload={() => false}
          maxCount={1}
          disabled={executing}
        >
          <p className="ant-upload-drag-icon">
            <InboxOutlined />
          </p>
          <p className="ant-upload-text">
            Click or drag CSV file to this area to upload
          </p>
          <p className="ant-upload-hint">
            Support for single CSV file upload. Max 10,000 rows.
          </p>
        </Dragger>

        <div style={{ marginTop: 16 }}>
          <Text strong>Import Type:</Text>
          <Radio.Group
            style={{ marginLeft: 16 }}
            value={importType}
            onChange={(e) => handleImportTypeChange(e.target.value)}
            disabled={executing}
          >
            <Space direction="vertical">
              {importTypeOptions.map((option) => (
                <Radio key={option.value} value={option.value}>
                  {option.label}
                </Radio>
              ))}
            </Space>
          </Radio.Group>
        </div>
      </ProCard>

      <ProCard
        title="CSV Format"
        extra={
          <Button
            icon={<DownloadOutlined />}
            onClick={handleDownloadTemplate}
            size="small"
          >
            Download Template
          </Button>
        }
        style={{ marginBottom: 16 }}
      >
        <Paragraph>
          <pre style={{ margin: 0 }}>
{`sku_id,available_qty
10001,100
10002,50
10003,200`}
          </pre>
        </Paragraph>
      </ProCard>

      {previewData && (
        <>
          <ProCard title="Preview" style={{ marginBottom: 16 }}>
            <ProTable<InventoryAPI.ImportPreviewRow>
              dataSource={previewData.rows}
              columns={previewColumns}
              rowKey="row_number"
              search={false}
              options={false}
              pagination={{
                pageSize: 10,
                showSizeChanger: true,
              }}
              loading={previewLoading}
              size="small"
            />
          </ProCard>

          <ProCard style={{ marginBottom: 16 }}>
            <Space size="large">
              <Text>
                Valid: <Text strong type="success">{previewData.stats.valid}</Text>
              </Text>
              <Text>
                Errors: <Text strong type="danger">{previewData.stats.errors}</Text>
              </Text>
              <Text>
                Skipped: <Text strong>{previewData.stats.skipped}</Text>
              </Text>
              <Text>
                Total: <Text strong>{previewData.stats.total}</Text>
              </Text>
            </Space>

            {executing && (
              <Progress
                percent={progress}
                status="active"
                style={{ marginTop: 16 }}
              />
            )}

            <div style={{ marginTop: 16, textAlign: 'right' }}>
              <Space>
                <Button onClick={handleCancel} disabled={executing}>
                  Cancel
                </Button>
                <Button
                  type="primary"
                  onClick={handleExecute}
                  loading={executing}
                  disabled={previewData.stats.valid === 0}
                >
                  Execute Import
                </Button>
              </Space>
            </div>
          </ProCard>
        </>
      )}
    </PageContainer>
  );
};

export default ImportPage;
