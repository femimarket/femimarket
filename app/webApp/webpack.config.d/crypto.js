config.resolve = config.resolve || {};
config.resolve.fallback = Object.assign({}, config.resolve.fallback, { crypto: false, path: false, fs: false });
