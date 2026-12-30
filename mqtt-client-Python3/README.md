# Python MQTT client examples

In this repository we provide examples for:
* Establishing TCP, TLS, and Websocket connection to the MQTT Broker.
* Publish and Subscribe to MQTT topics.
* Transferring files over MQTT connection to the EMQX MQTT broker using the [EMQX File Transfer](https://www.emqx.io/docs/en/v5/file-transfer/introduction.html) feature.

For more documentation on the use of the python paho-mqtt client, see the [Python Client - documentation](https://www.eclipse.org/paho/index.php?page=clients/python/docs/index.php)

## Prerequisites
* Python 3.4+


## Installation
```bash
pip install paho-mqtt
```


## Run
```bash
python3 pub_sub_tcp.py
``` 

The example generates a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and prints it. broker.emqx.io gives each username its own topic space: to exchange messages with the example from another client, such as MQTTX, use the printed username in that client.

The `pub_*.py` and `sub_*.py` examples are separate programs. Start the subscriber first, then pass the username it prints to the publisher:
```bash
python3 sub_tcp.py
# in another terminal
MQTT_USERNAME=<printed username> python3 pub_tcp.py
```


## Other
[How to use MQTT in Python (Paho)](https://www.emqx.io/blog/how-to-use-mqtt-in-python)
[Comparison of Python MQTT clients](https://www.emqx.io/blog/comparision-of-python-mqtt-client)
