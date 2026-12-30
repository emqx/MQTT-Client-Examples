# PHP MQTT 客户端使用示例

在本示例中我们提供了 TCP、TLS 协议连接到 MQTT Broker 示例代码。

示例选择了 composer 上下载量最高的 `php-mqtt/client` 这个客户端库，也有[一些](https://packagist.org/search/?query=mqtt)优秀的基于 [Swoole](https://www.swoole.com/) 的客户端库欢迎大家去使用，提交 sample 与名单到此仓库中。

有关 php-mqtt/client 更多使用文档请参阅 [Packagist php-mqtt/client](https://packagist.org/packages/php-mqtt/client)。

## 前提

PHP 7.4 及以上版本

## 安装

```bash
composer require php-mqtt/client
```

## 运行

```bash
python pubsub_tcp.php
```

示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`）并打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与示例互通消息，请在该客户端中使用打印出的用户名。

## 参阅

[如何在 PHP 中使用 MQTT](https://www.emqx.com/zh/blog/how-to-use-mqtt-in-php)
