# Golang One-Way TLS Connection Example

## Install

```shell script
go get github.com/eclipse/paho.mqtt.golang
go get github.com/gorilla/websocket
go get golang.org/x/net/proxy
```

## Run

### Certificate Generation

```bash
# generate service certificate
./server.sh
```

### Run Pub and Sub

```bash
# Ca-signed server cert
go run main.go -host broker.emqx.io -port 8883

# self-signed server cert
go run main.go -host 127.0.0.1 -port 8883 --cafile ./server/server-ca.crt
```

The example generates a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and prints it. broker.emqx.io gives each username its own topic space: to exchange messages with the example from another client, such as MQTTX, use the printed username in that client.
