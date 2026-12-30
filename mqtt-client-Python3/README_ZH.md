# Python MQTT 客户端使用示例
在本示例中我们提供了 TCP、Websocket、TLS、Websockets 协议连接到 MQTT Broker 示例代码。
有关 Python paho-mqtt 客户端更多使用文档，请参阅 [paho-mqtt 官方文档](https://www.eclipse.org/paho/index.php?page=clients/python/docs/index.php)。


## 前提
* 仅支持 Python 3.4+ 版本


## 安装
```bash
pip install paho-mqtt
```


## 运行
```bash
python3 pub_sub_tcp.py
``` 

示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`）并打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与示例互通消息，请在该客户端中使用打印出的用户名。

`pub_*.py` 和 `sub_*.py` 是两个独立的程序。请先启动订阅端，再把它打印出的用户名传给发布端：
```bash
python3 sub_tcp.py
# 在另一个终端中
MQTT_USERNAME=<打印出的用户名> python3 pub_tcp.py
```

## 参阅
[如何在 Python 中使用 MQTT](https://www.emqx.cn/blog/how-to-use-mqtt-in-python)

