# Java MQTT client examples

- MQTT client：[Eclipse Paho Java Client](https://github.com/eclipse/paho.mqtt.java)
- Build tool：Maven

## Compile
```
mvn compile
```

The examples generate a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and print it. broker.emqx.io gives each username its own topic space: to exchange messages with an example from another client, such as MQTTX, use the printed username in that client.

## Run one way TLS authentication sample

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttOneWayTlsSample"
```

## Run two way TLS authentication sample

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttTwoWayTlsSample"
```

## Run file transfer sample

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttFileTransferSample"  -Dexec.args="-b tcp://broker.emqx.io:1883 -f /tmp/file.txt"
```

Args:

```
Args:
-h Help information
-b MQTT broker url [default: tcp://broker.emqx.io:1883]
-f The absolute path of the file to be uploaded [Required]
-u Username [default: random emqx-<16 hex characters>]
-z Password [default: public]
```


## Run MqttExample

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample"

# TCP
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-b tcp://broker.emqx.io:1883"

# Websocket
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-b ws://broker.emqx.io:8083/mqtt"

# Subscribe in one terminal, then publish in another with the username printed by the subscriber
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-a subscribe"
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.MqttExample" -Dexec.args="-a publish -u <printed username>"
```

Args:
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

## Run SubscribeSample and PublishSample

Start the subscriber first. Then start the publisher in another terminal and pass it the username printed by the subscriber:

```bash
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.SubscribeSample"
mvn exec:java -Dexec.mainClass="io.emqx.mqtt.PublishSample" -Dexec.args="<printed username>"
```
