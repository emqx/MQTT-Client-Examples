# C# MQTT 客户端使用示例
在本示例中我们提供了 C# 订阅主题和发送信息的示例代码。
有关 MQTTnet 客户端更多使用文档，请参阅 [MQTTnet 官方文档](https://github.com/dotnet/MQTTnet)。


## 运行
在publish或者subscribe目录下执行以下命令
```bash
dotnet run
```

示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`）并打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与示例互通消息，请在该客户端中使用打印出的用户名。

如需让发布端的消息到达订阅端，请先启动订阅端，再把它打印出的用户名传给发布端：
```bash
# 在 subscribe 目录下
dotnet run
# 在另一个终端中，在 publish 目录下
dotnet run -- <打印出的用户名>
```

