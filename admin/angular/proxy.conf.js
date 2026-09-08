/** Dev proxy: browser `/api/*` → LocoRealt API. */
function apiTarget() {
  const fromProxy = process.env.LOCOREALT_API_PROXY;
  if (fromProxy) {
    return fromProxy.replace(/\/$/, '');
  }
  const bind = process.env.LOCOREALT_BIND || '127.0.0.1:8081';
  if (bind.startsWith('http://') || bind.startsWith('https://')) {
    return bind.replace(/\/$/, '');
  }
  return `http://${bind}`;
}

module.exports = {
  '/api': {
    target: apiTarget(),
    secure: false,
    changeOrigin: true,
    pathRewrite: { '^/api': '' },
    logLevel: 'warn',
  },
  '/uploads': {
    target: apiTarget(),
    secure: false,
    changeOrigin: true,
    logLevel: 'warn',
  },
};
