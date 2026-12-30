# Java MQTT 客户端使用示例

- 客户端库：[Eclipse Paho Java Client](https://github.com/eclipse/paho.mqtt.java)
- 构建工具：Maven

## 编译
```
mvn compile
```

示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`）并打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与示例互通消息，请在该客户端中使用打印出的用户名。

## 运行单向 TLS 认证示例

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttOneWayTlsSample"
```

## 运行双向 TLS 认证示例

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttTwoWayTlsSample"
```

## 运行文件传输示例

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttFileTransferSample"  -Dexec.args="-b tcp://broker.emqx.io:1883 -f /tmp/file.txt"
```

参数：

```
Args:
-h Help information
-b MQTT broker url [default: tcp://broker.emqx.io:1883]
-f The absolute path of the file to be uploaded [Required]
-u Username [default: random emqx-<16 hex characters>]
-z Password [default: public]
```

## 运行 MqttExample

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample"

# TCP
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-b tcp://broker.emqx.io:1883"

# Websocket
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-b ws://broker.emqx.io:8083/mqtt"

# 在一个终端中订阅，然后在另一个终端中使用订阅端打印出的用户名发布消息
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-a subscribe"
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-a publish -u <打印出的用户名>"
```

参数：
```
Args:
-h Help information
-b MQTT broker url [default: tcp://broker.emqx.io:1883]
-a publish/subscribe action [default: publish]
-u Username [default: random emqx-<16 hex characters>]
-z Password [default: public]
-c Clean session [default: true]
-t Publish/Subscribe topic [default: test/topic]
-q QoS [default: 0]
```

## 运行 SubscribeSample 和 PublishSample

请先启动订阅端，然后在另一个终端中启动发布端，并把订阅端打印出的用户名传给它：

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.SubscribeSample"
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.PublishSample" -Dexec.args="<打印出的用户名>"
```
