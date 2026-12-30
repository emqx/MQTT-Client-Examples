# Go MQTT 客户端使用示例
在本示例中我们提供了 TCP、Websocket、TLS、Websockets 协议连接到 MQTT Broker 示例代码。
有关 Go paho-mqtt 客户端更多使用文档，请参阅 [paho-mqtt 官方文档](https://godoc.org/github.com/eclipse/paho.mqtt.golang)。


## 前提
* 支持 go 1.13+

## 安装
```shell script
go get github.com/eclipse/paho.mqtt.golang
go get github.com/gorilla/websocket
go get golang.org/x/net/proxy
```

## 运行
```shell script
go run main.go -protocol mqtt -port 1883 
``` 

示例启动时会生成一个随机用户名（例如 `emqx-1a2b3c4d5e6f7a8b`）并打印出来。broker.emqx.io 为每个用户名提供独立的主题空间：如需在其他客户端（例如 MQTTX）中与示例互通消息，请在该客户端中使用打印出的用户名。

如需将订阅端和发布端作为两个独立的程序运行，请把第一个程序打印出的用户名传给第二个程序：

```shell script
go run main.go -action sub
# 在另一个终端中
go run main.go -action pub -username <打印出的用户名>
```

## 参数

```shell script
usage: go run main.go 
          -host string
                server hostname or IP (default "broker.emqx.io")
          -port int
                server port (default 1883)
          -protocol string
                mqtt/mqtts/ws/wss (default "mqtt")
          -action string
                pub/sub/pub_sub action (default "pub_sub")
          -topic string
                publish/subscribe topic (default "golang-mqtt/test")
          -qos int
                MQTT QOS
          -username string
                username (default: a random "emqx-" + 16 hex characters)
          -password string
                password (default "public")
          -tls
                Enable TLS/SSL
          -cacert string
                tls cacert (default "./broker.emqx.io-ca.crt")
```