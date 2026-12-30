# Elixir MQTT client examples
In this example we provide example code for [Elixir](https://elixir-lang.org/) to subscribe to topics and send messages.
We use [`emqtt`](https://github.com/emqx/emqtt) client. For more documentation, see [`emqtt` documentation](https://github.com/emqx/emqtt/blob/master/README.md).

We demonstrate
* basic publish/subscribe operations with different QOS;
* options to connect to the broker securely via TLS.

## Run
Execute the following commands

```bash
elixir mqtt.exs
elixir mqtt_tls.exs
```

The examples generate a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and print it. broker.emqx.io gives each username its own topic space: to exchange messages with an example from another client, such as MQTTX, use the printed username in that client.

Elixir may ask permission to install Hex client before running the scripts.
