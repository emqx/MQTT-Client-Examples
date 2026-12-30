# MQTT Client Examples

This repository contains examples of MQTT clients using the MQTT 3.1, 3.1.1, and 5.0 protocols. You can use these examples to learn about the MQTT protocol and how to use MQTT clients with any MQTT broker.

**IMPORTANT SECURITY TIP**: Before submitting any code changes, please remove your own username and password from the examples' configuration files. This will prevent any unintended access to your MQTT broker.

## MQTT Broker for Testing

If you want to test these examples, you can use the MQTT broker provided by EMQ X at `broker.emqx.io`. Please note that this is a public broker and should not be used for production.

The broker supports the following protocols:

- Broker: broker.emqx.io
- TCP Port: 1883
- WebSocket Port: 8083
- SSL/TLS Port: 8883
- WebSocket Secure Port: 8084
- Username: use a unique, hard-to-guess username, for example a long random string

broker.emqx.io gives each username its own topic space, so use the same username in all clients that need to exchange messages. The examples generate a random username such as `emqx-1a2b3c4d5e6f7a8b` at start and print it: use the printed username in any other client, such as MQTTX, that should exchange messages with an example.

Regarding the CA certificate download link for the Free Public MQTT Broker, you can visit: https://assets.emqx.com/data/broker.emqx.io-ca.crt

## Directory Structure

Each directory contains examples in the respective programming language. Examples are organized into folders, with each folder containing an example program. Please see the README file for each example program to learn how to run the example.

## Contributing

If you have any suggestions or improvements regarding MQTT client examples, feel free to submit a pull request. Before submitting a PR, please make sure that you have tested your code and passed all test cases.

## License

This repository is licensed under the MIT License. Please see the LICENSE file for more information