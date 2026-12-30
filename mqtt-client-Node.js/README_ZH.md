# Node.js MQTT 客户端使用示例

在本示例中我们提供了 TCP、Websocket、TLS、Websockets 协议连接到 MQTT Broker 示例代码。

有单独的文件用于使用 TLS 和双向 TLS 认证：`index-tls.js` 和 `index-tls-two-way.js`。

有关 Node.js MQTT.js 客户端的更多使用文档, 请参阅 [MQTT.js 文档](https://github.com/mqttjs/MQTT.js)

## 准备工作

- 安装 Node.js 和 NPM

- 安装依赖

  ```bash
  npm install
  // 或者使用 yarn
  yarn
  ```

- 运行

  ```bash
  npm start
  // 或者使用 yarn
  yarn start
  ```

## 使用说明

对于基本用法（TCP 或 WebSocket），请使用 index.js 文件：

```bash
node index.js
```

对于 TLS 连接，请使用 index-tls.js 文件：

```bash
node index-tls.js
```

对于双向 TLS 连接，请使用 index-tls-two-way.js 文件：

```bash
node index-tls-two-way.js
```

示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`）并打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与示例互通消息，请在该客户端中使用打印出的用户名。
