# ESP8266 MQTT 客户端使用示例
在本示例中我们提供了 TCP 协议连接到 MQTT Broker 示例代码。
有关 ESP8266 MQTT 客户端更多使用文档，请参阅 [ESP8266 MQTT 官方文档](https://pubsubclient.knolleary.net/)。


## 前提
* Arduino ESP8266 开发板管理地址: http://arduino.esp8266.com/stable/package_esp8266com_index.json


## 安装
```
Sketch -> Include Library -> Manage Libraries... -> Type PubSub in Search field -> Install
```

## 文件
* esp_connect_mqtt.ino: ESP8266 连接到 MQTT 服务器
* esp_mqtt_led.ino: ESP8266 远程控制 LED 灯
* temp_hum.ino: ESP8266 上报温湿度数据

## 用户名
每个示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`），并在串口监视器中打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与 ESP8266 互通消息（例如向 esp_mqtt_led.ino 发送 `on` 或 `off`），请在该客户端中使用打印出的用户名。

## 参阅
* [ESP8266 连接到 MQTT 服务器](https://www.emqx.cn/blog/esp8266-connects-to-the-public-mqtt-broker)
* [ESP8266 远程控制 LED 灯](https://www.emqx.cn/blog/esp8266_mqtt_led)
* [ESP8266 上报温湿度数据](https://www.emqx.cn/blog/upload-sensor-data-to-mqtt-cloud-service-via-nodemcu-esp8266)



