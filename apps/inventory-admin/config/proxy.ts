/**
 * @name 代理的配置
 * @see 在生产环境 代理是无法生效的，所以这里没有生产环境的配置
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
    // Inventory management APIs -> local inventory-service
    '/api/admin/inventory': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/admin/ledger': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/admin/dashboard': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    // Other APIs -> Azure
    '/api/': {
      target: AZURE_API_URL,
      changeOrigin: true,
      pathRewrite: { '^': '' },
    },
  },
  /**
   * @name 详细的代理配置
   * @doc https://github.com/chimurai/http-proxy-middleware
   */
  test: {
    '/api/admin/inventory': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/admin/ledger': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/admin/dashboard': {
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
    '/api/admin/inventory': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/admin/ledger': {
      target: INVENTORY_API_URL,
      changeOrigin: true,
      pathRewrite: { '^/api': '' },
    },
    '/api/admin/dashboard': {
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
