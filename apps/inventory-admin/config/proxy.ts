/**
 * @name 代理的配置
 * @see 在生产环境 代理は无法生效的，所以这里没有生产环境的配置
 * -------------------------------
 * The agent cannot take effect in the production environment
 * so there is no configuration of the production environment
 * For details, please see
 * https://pro.ant.design/docs/deploy
 *
 * @doc https://umijs.org/docs/guides/proxy
 */

// Environment variables with defaults
const INVENTORY_API_URL = process.env.INVENTORY_API_URL || 'http://127.0.0.1:8090';
const AZURE_API_URL = process.env.AZURE_API_URL || 'https://proapi.azurewebsites.net';

export default {
  // Local development proxy
  dev: {
    // Authentication APIs -> local inventory-service
    '/auth/': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
    },
    // Admin user management APIs -> local inventory-service
    '/v1/admin/users': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
    },
    // Inventory management APIs -> local inventory-service
    // /api/admin/* -> localhost:8090/admin/*
    '/api/admin/': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    // Other APIs -> Azure
    // /api/* -> azurewebsites/api/*
    '/api/': {
      target: AZURE_API_URL,
      changeOrigin: true,
      pathRewrite: { '^': '' },
    },
  },
  test: {
    '/auth/': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
    },
    '/v1/admin/users': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
    },
    '/api/admin/': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/': {
      target: AZURE_API_URL,
      changeOrigin: true,
      pathRewrite: { '^': '' },
    },
  },
  pre: {
    '/auth/': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
    },
    '/v1/admin/users': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
    },
    '/api/admin/': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/': {
      target: AZURE_API_URL,
      changeOrigin: true,
      pathRewrite: { '^': '' },
    },
  },
};
